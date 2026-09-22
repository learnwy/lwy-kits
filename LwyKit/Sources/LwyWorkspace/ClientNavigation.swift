import Observation

/// Navigation retains the current editor until a requested discard is accepted.
@MainActor
@Observable
final class ClientNavigation {
    private(set) var selection: String?
    var requiresConfirmation = false
    private var pendingSelection: String?

    init(selection: String?) { self.selection = selection }

    func select(_ next: String?, session: ClientSession) {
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
