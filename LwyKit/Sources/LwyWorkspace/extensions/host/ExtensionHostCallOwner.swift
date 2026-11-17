import Foundation

/// The attachment's execution budget. Retired documents keep their charges until real settlement.
@MainActor
public final class ExtensionHostCallOwner {
    private struct Key: Hashable {
        let generation: UUID
        let id: UInt64
    }

    private final class Call {
        var task: Task<Void, Never>?
        var deadline: Task<Void, Never>?
        var deliver: (@MainActor (HostReply) async -> Void)?
        let callKey: String?
        var cancelled = false

        init(callKey: String?, deliver: @escaping @MainActor (HostReply) async -> Void) {
            self.callKey = callKey
            self.deliver = deliver
        }

        func cancel() {
            cancelled = true
            deliver = nil
            deadline?.cancel()
            deadline = nil
            task?.cancel()
        }
    }

    private let capacity: Int
    private let pause: @Sendable () async throws -> Void
    private var generations: Set<UUID> = []
    private var calls: [Key: Call] = [:]
    private var closed = false

    /// Inject a smaller cap or an event-driven deadline in synthetic tests.
    public init(capacity: Int = 64,
                pause: @escaping @Sendable () async throws -> Void = { try await Task.sleep(for: .seconds(60)) }) {
        precondition(capacity > 0)
        self.capacity = capacity
        self.pause = pause
    }

    /// One document's delivery identity; opening another never resets execution capacity.
    public func open() -> UUID {
        let generation = UUID()
        if !closed { generations.insert(generation) }
        return generation
    }

    /// Revoke a document while retaining every unsettled call's charge.
    public func retire(_ generation: UUID) {
        generations.remove(generation)
        for (key, call) in calls where key.generation == generation { call.cancel() }
    }

    /// Connection replacement revokes all documents without replacing the attachment's budget.
    public func retireAll() {
        generations.removeAll()
        for call in calls.values { call.cancel() }
    }

    /// Terminal shutdown. A noncooperative handler remains charged until settlement.
    public func close() {
        closed = true
        retireAll()
    }

    func isActive(_ generation: UUID) -> Bool { !closed && generations.contains(generation) }

    /// Receive one message from an admitted controller/document channel.
    public func receive(_ message: Any, generation: UUID, services: ExtensionHostServices,
                        deliver: @escaping @MainActor (HostReply) async -> Void) {
        guard isActive(generation) else { return }
        if let cancel = Self.cancel(from: message) {
            let key = Key(generation: generation, id: cancel.id)
            if calls[key]?.callKey == cancel.callKey { calls[key]?.cancel() }
            return
        }
        guard let request = ExtensionHostProtocol.request(from: message) else { return }
        if request.method != "call" {
            Task { @MainActor [weak self] in
                let reply = await ExtensionHostProtocol.answer(request, services: services)
                if self?.generations.contains(generation) == true { await deliver(reply) }
            }
            return
        }
        let key = Key(generation: generation, id: request.id)
        guard calls[key] == nil, calls.count < capacity else {
            Task { @MainActor [weak self] in
                guard self?.generations.contains(generation) == true else { return }
                await deliver(ExtensionHostProtocol.failure(id: request.id, error: "host call unavailable", callKey: request.callKey))
            }
            return
        }
        let call = Call(callKey: request.callKey, deliver: deliver)
        calls[key] = call
        call.task = Task { @MainActor [weak self, call] in
            let reply = await ExtensionHostProtocol.answer(request, services: services)
            let delivery = call.deliver
            call.deliver = nil
            call.deadline?.cancel()
            call.deadline = nil
            call.task = nil
            self?.calls[key] = nil
            if !call.cancelled, self?.generations.contains(generation) == true { await delivery?(reply) }
        }
        let pause = pause
        call.deadline = Task { @MainActor [weak call] in
            do { try await pause() } catch { return }
            call?.cancel()
        }
    }

    private static func cancel(from message: Any) -> HostCancel? {
        guard JSONSerialization.isValidJSONObject(message),
              let data = try? JSONSerialization.data(withJSONObject: message),
              let cancel = try? JSONDecoder().decode(HostCancel.self, from: data),
              cancel.lwyHost == ExtensionHostProtocol.version, cancel.kind == .cancel,
              ExtensionHostProtocol.valid(id: cancel.id, callKey: cancel.callKey) else { return nil }
        return cancel
    }
}
