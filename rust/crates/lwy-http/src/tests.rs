use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

const PURPOSE: Purpose = Purpose::new("fixture");

/// A loopback HTTP/1.1 server: `/hop?to=<url>` answers `302` to `<url>`, anything else `200`
/// with the path as body. Returns its base URL and a counter of accepted connections.
async fn serve() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                return;
            };
            counter.fetch_add(1, Ordering::SeqCst);
            let mut buf = vec![0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).into_owned();
            let path = head.split(' ').nth(1).unwrap_or("/").to_string();
            let reply = match path.strip_prefix("/hop?to=") {
                Some(to) => format!(
                    "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                ),
                None => format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{path}",
                    path.len()
                ),
            };
            let _ = socket.write_all(reply.as_bytes()).await;
        }
    });
    (base, hits)
}

fn client(policy: &Policy, endpoints: &[&str]) -> Client {
    let hook = AllowOrigins::from_endpoints(endpoints).unwrap();
    Client::new(PURPOSE, policy, Arc::new(hook)).unwrap()
}

fn remote() -> Policy {
    Policy::remote(Duration::from_secs(5)).with_proxy(Proxy::None)
}

#[tokio::test]
async fn hook_refuses_an_undeclared_origin_before_any_connection() {
    let (admitted, _) = serve().await;
    let (other, other_hits) = serve().await;
    let client = client(&remote(), &[&admitted]);
    match client.get(format!("{other}/x")) {
        Err(HttpError::Refused { purpose, host }) => {
            assert_eq!(purpose, "fixture");
            assert_eq!(host, "127.0.0.1");
        }
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
    assert_eq!(other_hits.load(Ordering::SeqCst), 0);
    let body = client.get(format!("{admitted}/ok")).unwrap().send().await;
    assert_eq!(body.unwrap().text().await.unwrap(), "/ok");
}

#[tokio::test]
async fn a_redirect_to_another_origin_is_refused() {
    let (admitted, _) = serve().await;
    let (other, other_hits) = serve().await;
    let client = client(&remote(), &[&admitted]);
    let error = client
        .get(format!("{admitted}/hop?to={other}/stolen"))
        .unwrap()
        .send()
        .await
        .unwrap_err();
    assert!(is_refused(&error), "{error:?}");
    assert_eq!(other_hits.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_redirect_inside_the_admitted_set_is_followed() {
    let (admitted, _) = serve().await;
    let (second, second_hits) = serve().await;
    let client = client(&remote(), &[&admitted, &second]);
    let response = client
        .get(format!("{admitted}/hop?to={second}/landed"))
        .unwrap()
        .send()
        .await
        .unwrap();
    assert_eq!(response.text().await.unwrap(), "/landed");
    assert_eq!(second_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn redirects_none_returns_the_redirect_unfollowed() {
    let (admitted, hits) = serve().await;
    let client = client(&Policy::local(Duration::from_secs(5)), &[&admitted]);
    let response = client
        .get(format!("{admitted}/hop?to={admitted}/next"))
        .unwrap()
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

/// `describe_error` names the failure without the URL that `reqwest::Error` displays.
#[tokio::test]
async fn described_errors_carry_no_url() {
    const SECRET: &str = "token=hunter2";
    let assert_hidden = |error: &reqwest::Error, category: &str| {
        assert!(error.to_string().contains(SECRET), "fixture shows the URL");
        assert_eq!(describe_error(error), category);
    };

    // Connection refused: a port that was bound and released.
    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let error = client(&remote(), &[&base])
        .get(format!("{base}/x?{SECRET}"))
        .unwrap()
        .send()
        .await
        .unwrap_err();
    assert_hidden(&error, "connection failed");

    // Timeout: a server that accepts and never answers.
    let silent = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", silent.local_addr().unwrap());
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((socket, _)) = silent.accept().await {
            held.push(socket);
        }
    });
    let policy = Policy::remote(Duration::from_millis(200)).with_proxy(Proxy::None);
    let error = client(&policy, &[&base])
        .get(format!("{base}/x?{SECRET}"))
        .unwrap()
        .send()
        .await
        .unwrap_err();
    assert_hidden(&error, "timed out");

    // A refused redirect hop.
    let (admitted, _) = serve().await;
    let (other, _) = serve().await;
    let error = client(&remote(), &[&admitted])
        .get(format!("{admitted}/hop?to={other}/x?{SECRET}"))
        .unwrap()
        .send()
        .await
        .unwrap_err();
    assert_eq!(describe_error(&error), "egress refused");
    assert!(!describe_error(&error).contains(SECRET));
}

#[test]
fn origins_compare_scheme_host_and_effective_port() {
    let hook = AllowOrigins::from_endpoints(["https://Open.Example.org/apis?key=secret"]).unwrap();
    let admits = |url: &str| hook.admits(PURPOSE, &Url::parse(url).unwrap());
    assert!(admits("https://open.example.org:443/other"));
    assert!(!admits("http://open.example.org/other"));
    assert!(!admits("https://open.example.org:8443/"));
    assert!(!admits("https://evil.example.org/"));
    assert!(!AllowOrigins::default().admits(PURPOSE, &Url::parse("https://a.test/").unwrap()));
}

#[test]
fn endpoints_must_be_absolute_and_errors_hide_them() {
    let error = AllowOrigins::from_endpoints(["/relative?token=secret"]).unwrap_err();
    assert!(matches!(error, HttpError::InvalidEndpoint));
    assert!(!error.to_string().contains("secret"));
}
