import CryptoKit
import Foundation
@testable import LwyDaemon
import Security
import Testing

private let fixturePin = TLSPin(fingerprint: String(repeating: "a", count: 64))!
private let peer = TLSPeer(host: "192.168.1.5", port: 3456)

#if os(macOS)
/// A one-connection loopback server records decrypted HTTP bytes after the TLS handshake.
/// Its temporary certificate intentionally has the daemon's long validity and no EKU.
private struct SyntheticTLSServer {
    struct Failed: Error {}

    let port: Int
    let receipt: URL
    let process: Process

    static func start(cert: URL, key: URL, directory: URL) throws -> Self {
        let portFile = directory.appendingPathComponent("port-\(UUID().uuidString)")
        let receipt = directory.appendingPathComponent("request-\(UUID().uuidString)")
        let server = Process()
        server.executableURL = URL(fileURLWithPath: "/usr/bin/python3")
        server.arguments = ["-c", #"""
        import pathlib, socket, ssl, sys
        cert, key, port_file, receipt = sys.argv[1:]
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(cert, key)
        with socket.socket() as listener:
            listener.bind(('127.0.0.1', 0))
            listener.listen(1)
            pathlib.Path(port_file).write_text(str(listener.getsockname()[1]))
            request = b''
            try:
                connection, _ = listener.accept()
                with context.wrap_socket(connection, server_side=True) as tls:
                    tls.settimeout(3)
                    request = tls.recv(65536)
                    while b'synthetic-code' not in request and len(request) < 65536:
                        chunk = tls.recv(65536)
                        if not chunk:
                            break
                        request += chunk
                    if request:
                        tls.sendall(b'HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}')
            except (OSError, ssl.SSLError):
                pass
            pathlib.Path(receipt).write_bytes(request)
        """#, cert.path, key.path, portFile.path, receipt.path]
        server.standardOutput = FileHandle.nullDevice
        server.standardError = FileHandle.nullDevice
        try server.run()
        for _ in 0 ..< 100 {
            if let content = try? String(contentsOf: portFile, encoding: .utf8),
               let port = Int(content) {
                return Self(port: port, receipt: receipt, process: server)
            }
            if !server.isRunning { break }
            Thread.sleep(forTimeInterval: 0.02)
        }
        if server.isRunning { server.terminate() }
        server.waitUntilExit()
        throw Failed()
    }

    func finish() throws -> Data {
        for _ in 0 ..< 100 {
            if !process.isRunning { break }
            Thread.sleep(forTimeInterval: 0.02)
        }
        stop()
        return try Data(contentsOf: receipt)
    }

    func stop() {
        if process.isRunning { process.terminate() }
        process.waitUntilExit()
    }
}

private func runOpenSSL(_ arguments: [String]) throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/openssl")
    process.arguments = arguments
    process.standardOutput = FileHandle.nullDevice
    process.standardError = FileHandle.nullDevice
    try process.run()
    process.waitUntilExit()
    guard process.terminationStatus == 0 else { throw SyntheticTLSServer.Failed() }
}
#endif

@Suite("Pinned TLS transport")
struct PinnedTransportTests {
    @Test("A pin accepts 64 hex digits or 32 colon pairs, in either case, and nothing else")
    func pinGrammar() {
        let colon = Array(repeating: "AA", count: 32).joined(separator: ":")
        #expect(TLSPin(fingerprint: colon)?.sha256 == String(repeating: "a", count: 64))
        #expect(TLSPin(fingerprint: String(repeating: "B", count: 64))?.sha256 == String(repeating: "b", count: 64))
        #expect(TLSPin(fingerprint: "abcd") == nil)
        #expect(TLSPin(fingerprint: String(repeating: "g", count: 64)) == nil)
    }

    @Test("The TLS challenge matches host, port and the DER SHA-256 before trust")
    func challengePin() throws {
        let der = Data("abc".utf8)
        let known = try #require(TLSPin(fingerprint: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"))
        func check(_ observed: TLSPeer, _ pin: TLSPin) -> DaemonClientError? {
            PinnedServerTrustDelegate.rejection(expected: peer, observed: observed, pin: pin, certificateDER: der)
        }
        #expect(check(peer, known) == nil)
        #expect(check(peer, fixturePin) == .fingerprintMismatch)
        #expect(check(TLSPeer(host: "192.168.1.6", port: 3456), known) == .untrustedCertificate)
        #expect(check(TLSPeer(host: "192.168.1.5", port: 3457), known) == .untrustedCertificate)
    }

    @Test("A daemon-style self-signed leaf is authenticated by its exact DER pin")
    func pinnedSelfSignedTrust() throws {
        // Synthetic P-256 certificate for 192.168.1.5, valid 2026–2046, with no EKU.
        // This matches the daemon's long-lived self-signed certificate style. No key is retained.
        let certificateBase64 = "MIIBsDCCAVagAwIBAgIUNOvYaFgg81XysrgYzxbsVdmFE3YwCgYIKoZIzj0EAwIwKDEmMCQGA1UEAwwdbHd5IHN5bnRoZXRpYyBwYWlyaW5nIGZpeHR1cmUwHhcNMjYwOTI3MTkzNzUzWhcNNDYwOTIyMTkzNzUzWjAoMSYwJAYDVQQDDB1sd3kgc3ludGhldGljIHBhaXJpbmcgZml4dHVyZTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABBD7/W9EKBokxVyrIsyukN1SfDxFciQV7ktvqKuVQRwDoeY2r54BveOn100Av1+q57OQhwIR9gdEb6tj/iIOTsujXjBcMB0GA1UdDgQWBBSh7mGP+S1HkIrE7vkFRVkZlfF2NTAfBgNVHSMEGDAWgBSh7mGP+S1HkIrE7vkFRVkZlfF2NTAPBgNVHREECDAGhwTAqAEFMAkGA1UdEwQCMAAwCgYIKoZIzj0EAwIDSAAwRQIhAPPDU6ytuYsdgENZrub+6kVda9qDaawh2l8z8H93jB1HAiAnA7NrsDR6x15NEye3fXdDAzzXH71iDnBQ/JSM2qdAAQ=="
        let der = try #require(Data(base64Encoded: certificateBase64))
        let certificate = try #require(SecCertificateCreateWithData(nil, der as CFData))
        let pin = try #require(TLSPin(fingerprint: "1f640a877bbe23c51e4f2b5b089dcf9afb9a76ffa908e0bd7f62335eecf137b0"))
        #expect(PinnedServerTrustDelegate.rejection(expected: peer, observed: peer, pin: pin, certificateDER: der) == nil)

        var trust: SecTrust?
        #expect(SecTrustCreateWithCertificates(
            certificate, SecPolicyCreateSSL(true, "192.168.1.5" as CFString), &trust
        ) == errSecSuccess)
        let challengeTrust = try #require(trust)
        #expect(PinnedServerTrustDelegate.rejection(expected: peer, observed: peer, pin: pin, trust: challengeTrust) == nil)
        #expect(PinnedServerTrustDelegate.rejection(expected: peer, observed: peer, pin: fixturePin,
                                                    trust: challengeTrust) == .fingerprintMismatch)
    }

    @Test("A pinned transport refuses anything but an HTTPS URL without login details")
    func refusesNonHTTPS() async {
        for value in ["http://192.168.1.5:3456/api/pair", "https://user@192.168.1.5:3456/api/pair"] {
            await #expect(throws: DaemonClientError.invalidRequest) {
                _ = try await PinnedTransport.send(URLRequest(url: URL(string: value)!), pin: fixturePin,
                                                   redirects: .refuseAll)
            }
        }
    }

    #if os(macOS)
    @Test("URLSession sends HTTP only after an exact daemon-style certificate pin")
    func livePinnedTLSChallenge() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("lwy-pinned-tls-\(UUID().uuidString)")
        try FileManager.default.createDirectory(
            at: directory, withIntermediateDirectories: false,
            attributes: [.posixPermissions: 0o700]
        )
        defer { try? FileManager.default.removeItem(at: directory) }
        let cert = directory.appendingPathComponent("cert.pem")
        let key = directory.appendingPathComponent("key.pem")
        let derFile = directory.appendingPathComponent("cert.der")
        try runOpenSSL(["req", "-x509", "-newkey", "rsa:2048",
                        "-keyout", key.path, "-out", cert.path, "-nodes", "-days", "7300",
                        "-subj", "/CN=lwy-test"])
        try runOpenSSL(["x509", "-in", cert.path, "-outform", "DER", "-out", derFile.path])
        let pin = try #require(TLSPin(fingerprint: SHA256.hash(data: Data(contentsOf: derFile))
                .map { String(format: "%02x", $0) }.joined()))

        let accepted = try SyntheticTLSServer.start(cert: cert, key: key, directory: directory)
        defer { accepted.stop() }
        var request = URLRequest(url: URL(string: "https://127.0.0.1:\(accepted.port)/api/pair")!)
        request.httpMethod = "POST"
        request.httpBody = Data("synthetic-code".utf8)
        let (body, response) = try await PinnedTransport.send(request, pin: pin, redirects: .refuseAll)
        #expect((response as? HTTPURLResponse)?.statusCode == 200)
        #expect(body == Data("{}".utf8))
        let received = try accepted.finish()
        #expect(received.range(of: Data("synthetic-code".utf8)) != nil)

        let rejected = try SyntheticTLSServer.start(cert: cert, key: key, directory: directory)
        defer { rejected.stop() }
        request.url = URL(string: "https://127.0.0.1:\(rejected.port)/api/pair")!
        let wrong = try #require(TLSPin(fingerprint: String(repeating: "0", count: 64)))
        await #expect(throws: DaemonClientError.fingerprintMismatch) {
            _ = try await PinnedTransport.send(request, pin: wrong, redirects: .refuseAll)
        }
        #expect(try rejected.finish().isEmpty)
    }
    #endif

    @Test("Pairing declines redirects; status reads allow only the same origin")
    func redirectPolicy() {
        let from = URL(string: "https://192.168.1.5:3456/api/pair")!
        let same = URL(string: "https://192.168.1.5:3456/api/device/display-awake")!
        let other = URL(string: "https://192.168.1.6:3456/api/device/display-awake")!
        #expect(!RedirectPolicy.refuseAll.allows(from: from, to: same))
        #expect(RedirectPolicy.sameOrigin.allows(from: from, to: same))
        #expect(!RedirectPolicy.sameOrigin.allows(from: from, to: other))
    }
}
