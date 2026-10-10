import Observation

/// Navigation retains the current editor until a requested discard is accepted.
@MainActor
@Observable
final class ClientNavigation {
    private(set) var selection: String?
    var requiresConfirmation = false
    private var pendingSelection: String?
    /// Former feature id → current id, so a selected or persisted old id lands on its feature.
    private let aliases: [String: String]

    init(selection: String?, aliases: [String: String] = [:]) {
        self.aliases = aliases
        self.selection = selection.map { aliases[$0] ?? $0 }
    }

    func select(_ requested: String?, session: ClientSession) {
        let next = requested.map { aliases[$0] ?? $0 }
        guard next != selection else { cancel(); return }
        if let selection, session.hasUnsavedChanges(for: selection) {
            pendingSelection = next
            requiresConfirmation = true
        } else { selection = next }
    }

    func confirmDiscard(session: ClientSession) {
        guard requiresConfirmation else { return }
        if let selection { session.setUnsavedChanges(false, for: selection) }
        selection = pendingSelection
        pendingSelection = nil
        requiresConfirmation = false
    }

    func cancel() {
        pendingSelection = nil
        requiresConfirmation = false
    }
}
