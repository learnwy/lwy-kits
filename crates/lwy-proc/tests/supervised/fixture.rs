use std::io::{Read, Write};
use std::time::Duration;

#[expect(
    clippy::disallowed_methods,
    reason = "synthetic child host reads only explicitly injected fixture values"
)]
fn value(name: &str) -> String {
    std::env::var(name).unwrap()
}

#[test]
#[ignore = "only executed as an explicitly supervised synthetic child"]
pub fn child() {
    match value("LWY_PROC_FIXTURE").as_str() {
        "sleep" => std::thread::sleep(Duration::from_secs(30)),
        "stdout" => loop {
            std::io::stdout().write_all(&[b'o'; 8192]).unwrap();
        },
        "stderr" => loop {
            std::io::stderr().write_all(&[b'e'; 8192]).unwrap();
        },
        "echo" => {
            std::io::stdout().write_all(&[b'o'; 128 * 1024]).unwrap();
            std::io::stderr().write_all(&[b'e'; 128 * 1024]).unwrap();
            let mut input = Vec::new();
            std::io::stdin().read_to_end(&mut input).unwrap();
            std::io::stdout().write_all(&input).unwrap();
        }
        "failure" => panic!("synthetic child failure"),
        "descriptor" => {
            let fd: i32 = value("LWY_PROC_FD").parse().unwrap();
            assert_eq!(unsafe { libc::fcntl(fd, libc::F_GETFD) }, -1);
            assert_eq!(
                std::io::Error::last_os_error().raw_os_error(),
                Some(libc::EBADF)
            );
        }
        "limits" => limits(),
        "cpu" => loop {
            std::hint::black_box(1u64.wrapping_add(1));
        },
        "memory" => {
            let mut memory = vec![0u8; 64 * 1024 * 1024];
            for byte in &mut memory {
                unsafe { std::ptr::write_volatile(byte, 1) };
            }
            std::hint::black_box(&memory);
            std::thread::sleep(Duration::from_secs(30));
        }
        "memory-descendants" => {
            // The same resident pages count in each process's RSS. No process individually
            // allocates the group's threshold; the monitor must include descendant members.
            let mut memory = vec![0u8; 20 * 1024 * 1024];
            for byte in &mut memory {
                unsafe { std::ptr::write_volatile(byte, 1) };
            }
            std::hint::black_box(&memory);
            for _ in 0..2 {
                let pid = unsafe { libc::fork() };
                assert!(pid >= 0);
                if pid == 0 {
                    unsafe {
                        // Fault a private page in the descendant so its RSS is actually
                        // resident, rather than relying on lazy inherited page tables.
                        for offset in (0..memory.len()).step_by(4096) {
                            std::ptr::write_volatile(memory.as_mut_ptr().add(offset), 2);
                        }
                        libc::sleep(30);
                        libc::_exit(0)
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(30));
        }
        "churn" => {
            for _ in 0..20 {
                let pid = unsafe { libc::fork() };
                assert!(pid >= 0);
                if pid == 0 {
                    unsafe {
                        libc::usleep(10_000);
                        libc::_exit(0)
                    }
                }
                let mut status = 0;
                assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
            }
        }
        mode @ ("descendant-exit" | "descendant-wait") => descendant(mode == "descendant-wait"),
        _ => panic!("unknown synthetic child mode"),
    }
}

fn limits() {
    for (resource, soft, hard) in [
        (libc::RLIMIT_CPU, 1, 2),
        (libc::RLIMIT_NOFILE, 64, 64),
        (libc::RLIMIT_CORE, 0, 0),
    ] {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        assert_eq!(unsafe { libc::getrlimit(resource, &mut limit) }, 0);
        assert_eq!(limit.rlim_cur, soft);
        assert_eq!(limit.rlim_max, hard);
    }
    let mut opened = Vec::new();
    loop {
        match std::fs::File::open("/dev/null") {
            Ok(file) => opened.push(file),
            Err(error) => {
                assert_eq!(error.raw_os_error(), Some(libc::EMFILE));
                break;
            }
        }
    }
}

fn descendant(wait: bool) {
    use std::os::unix::ffi::OsStrExt;
    let marker =
        std::ffi::CString::new(std::ffi::OsStr::new(&value("LWY_PROC_MARKER")).as_bytes()).unwrap();
    let pid = unsafe { libc::fork() };
    assert!(pid >= 0);
    if pid == 0 {
        // Post-fork fixture performs only fixed syscalls with already allocated arguments.
        unsafe {
            if !wait {
                libc::close(0);
                libc::close(1);
                libc::close(2);
            }
            libc::usleep(500_000);
            let fd = libc::open(marker.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o600);
            if fd >= 0 {
                libc::close(fd);
            }
            libc::_exit(0);
        }
    }
    if wait {
        std::fs::write(value("LWY_PROC_READY"), b"ready").unwrap();
        std::thread::sleep(Duration::from_secs(30));
    }
}
