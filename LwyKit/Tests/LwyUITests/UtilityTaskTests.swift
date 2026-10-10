import Foundation
@testable import LwyUI
import Testing

@Suite("In-memory utility calculations")
@MainActor
struct UtilityTaskTests {
    @Test("Replacing a calculation prevents late output from overwriting its successor")
    func replacement() async throws {
        let firstEntered = DispatchSemaphore(value: 0)
        let firstRelease = DispatchSemaphore(value: 0)
        let firstFinished = DispatchSemaphore(value: 0)
        defer { firstRelease.signal() }
        let job = UtilityTask<String>()
        job.run {
            firstEntered.signal()
            firstRelease.wait()
            firstFinished.signal()
            return "obsolete"
        }
        try await waitUntil { signaled(firstEntered) }
        job.run { "current" }
        try await waitUntil { job.result == "current" }
        firstRelease.signal()
        try await waitUntil { signaled(firstFinished) }
        for _ in 0 ..< 20 { await Task.yield() }
        #expect(job.result == "current")
        #expect(job.error == nil)
        #expect(!job.isWorking)
    }

    @Test("Clearing a draft cancels owned work and drops errors and output")
    func clearing() async throws {
        let entered = DispatchSemaphore(value: 0)
        let release = DispatchSemaphore(value: 0)
        defer { release.signal() }
        let draft = UtilityStringDraft()
        draft.source = "private draft"
        draft.job.run {
            entered.signal()
            release.wait()
            try Task.checkCancellation()
            return "obsolete"
        }
        try await waitUntil { signaled(entered) }
        draft.clear()
        release.signal()
        for _ in 0 ..< 20 { await Task.yield() }
        #expect(draft.source.isEmpty)
        #expect(draft.job.result == nil)
        #expect(draft.job.error == nil)
        #expect(!draft.job.isWorking)
    }

    @Test("Source changes invalidate derived output while separate tool drafts remain intact")
    func drafts() async throws {
        let drafts = UtilitiesDrafts()
        drafts.colorSource = "#112233"
        drafts.base64.source = "你好"
        drafts.json.source = "{\"value\":1}"
        drafts.base64.job.run { "5L2g5aW9" }
        try await waitUntil { drafts.base64.job.result != nil }
        drafts.hash.source = "abc"
        #expect(drafts.base64.source == "你好")
        #expect(drafts.base64.job.result == "5L2g5aW9")
        drafts.base64.source = "new input"
        #expect(drafts.base64.job.result == nil)
        #expect(drafts.json.source == "{\"value\":1}")
        #expect(drafts.colorSource == "#112233")
        drafts.base64.source = "é"
        drafts.base64.job.run { "w6k=" }
        try await waitUntil { drafts.base64.job.result != nil }
        drafts.base64.source = "e\u{301}"
        #expect(drafts.base64.job.result == nil)
        drafts.json.inspect()
        try await waitUntil { drafts.json.job.result != nil }
        drafts.json.deep = false
        try await waitUntil { drafts.json.job.result != nil && !drafts.json.job.isWorking }
        #expect(drafts.json.job.result?.root.children.first?.value == "1")
    }

    private func signaled(_ semaphore: DispatchSemaphore) -> Bool {
        semaphore.wait(timeout: .now()) == .success
    }

    private func waitUntil(_ predicate: () -> Bool) async throws {
        let deadline = ContinuousClock.now + .seconds(3)
        while ContinuousClock.now < deadline {
            if predicate() { return }
            try await Task.sleep(for: .milliseconds(1))
        }
        Issue.record("Utility calculation did not finish before the deadline")
    }
}
