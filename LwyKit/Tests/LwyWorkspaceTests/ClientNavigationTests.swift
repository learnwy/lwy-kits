@testable import LwyWorkspace
import Testing

@Suite("Workspace protects editor drafts")
@MainActor
struct ClientNavigationTests {
    @Test("Canceling a feature switch retains the original editor and dirty state")
    func cancelRetainsDraft() {
        let session = ClientSession()
        let navigation = ClientNavigation(selection: "editor")
        session.setUnsavedChanges(true, for: "editor")
        navigation.select("other", session: session)
        #expect(navigation.selection == "editor")
        #expect(navigation.requiresConfirmation)
        navigation.cancel()
        #expect(navigation.selection == "editor")
        #expect(session.hasUnsavedChanges(for: "editor"))
        #expect(!navigation.requiresConfirmation)
    }

    @Test("Confirmed discard changes the feature and clears only its draft marker")
    func confirmChangesFeature() {
        let session = ClientSession()
        let navigation = ClientNavigation(selection: "editor")
        session.setUnsavedChanges(true, for: "editor")
        session.setUnsavedChanges(true, for: "separate-editor")
        navigation.select("other", session: session)
        navigation.confirmDiscard(session: session)
        #expect(navigation.selection == "other")
        #expect(!session.hasUnsavedChanges(for: "editor"))
        #expect(session.hasUnsavedChanges(for: "separate-editor"))
    }

    @Test("Saved content can navigate immediately")
    func savedContentNavigates() {
        let session = ClientSession()
        let navigation = ClientNavigation(selection: "editor")
        session.setUnsavedChanges(true, for: "editor")
        session.setUnsavedChanges(false, for: "editor")
        navigation.select("other", session: session)
        #expect(navigation.selection == "other")
        #expect(!navigation.requiresConfirmation)
    }
}

extension ClientNavigationTests {
    @Test("A stale discard action after cancellation cannot clear or close an editor")
    func staleConfirmation() {
        let session = ClientSession()
        let navigation = ClientNavigation(selection: "editor")
        session.setUnsavedChanges(true, for: "editor")
        navigation.select("utilities/json", session: session)
        navigation.cancel()
        navigation.confirmDiscard(session: session)
        #expect(navigation.selection == "editor")
        #expect(session.hasUnsavedChanges(for: "editor"))
    }

    @Test("Selecting the active feature withdraws a pending navigation request")
    func selectActiveCancelsPending() {
        let session = ClientSession()
        let navigation = ClientNavigation(selection: "editor")
        session.setUnsavedChanges(true, for: "editor")
        navigation.select("utilities/color", session: session)
        navigation.select("editor", session: session)
        #expect(!navigation.requiresConfirmation)
        navigation.confirmDiscard(session: session)
        #expect(navigation.selection == "editor")
        #expect(session.hasUnsavedChanges(for: "editor"))
    }
}

extension ClientNavigationTests {
    private static let aliases = ["manager-skill": "entities/skill", "tools.json": "utilities/json"]

    @Test("A draft marker reported under a renamed feature's old id still guards it, and discard clears it")
    func renamedDraftMarkerSurvives() {
        let session = ClientSession(featureAliases: Self.aliases)
        let navigation = ClientNavigation(selection: "manager-skill", aliases: Self.aliases)
        #expect(navigation.selection == "entities/skill")
        session.setUnsavedChanges(true, for: "manager-skill")
        #expect(session.hasUnsavedChanges(for: "entities/skill"))
        navigation.select("tools.json", session: session)
        #expect(navigation.requiresConfirmation)
        #expect(navigation.selection == "entities/skill")
        navigation.confirmDiscard(session: session)
        #expect(navigation.selection == "utilities/json")
        #expect(!session.hasUnsavedChanges(for: "manager-skill"))
        #expect(!session.hasUnsavedChanges)
    }

    @Test("Selecting a feature by its old id while it is active does not ask to discard")
    func aliasOfActiveFeature() {
        let session = ClientSession(featureAliases: Self.aliases)
        let navigation = ClientNavigation(selection: "entities/skill", aliases: Self.aliases)
        session.setUnsavedChanges(true, for: "entities/skill")
        navigation.select("manager-skill", session: session)
        #expect(!navigation.requiresConfirmation)
        #expect(navigation.selection == "entities/skill")
        #expect(session.hasUnsavedChanges(for: "manager-skill"))
    }
}
