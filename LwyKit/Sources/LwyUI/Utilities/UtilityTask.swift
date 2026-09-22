import Foundation
import Observation

/// Owns one replaceable in-memory calculation. Cancellation and identity checks prevent stale output.
@MainActor @Observable
final class UtilityTask<Value: Sendable> {
    private(set) var result: Value?
    private(set) var error: (any Error)?
    private(set) var isWorking = false
    @ObservationIgnored private var task: Task<Void, Never>?
    @ObservationIgnored private var revision = 0

    deinit { task?.cancel() }

    func clear() {
        revision += 1
        task?.cancel()
        task = nil
        result = nil
        error = nil
        isWorking = false
    }

    func run(_ operation: @escaping @Sendable () throws -> Value) {
        clear()
        isWorking = true
        let current = revision
        let worker = Task.detached(priority: .userInitiated) { try operation() }
        task = Task { [weak self] in
            do {
                let value = try await withTaskCancellationHandler {
                    try await worker.value
                } onCancel: { worker.cancel() }
                guard !Task.isCancelled, let self, current == self.revision else { return }
                self.result = value
                self.isWorking = false
                self.task = nil
            } catch {
                guard !Task.isCancelled, let self, current == self.revision else { return }
                self.error = error
                self.isWorking = false
                self.task = nil
            }
        }
    }
}
