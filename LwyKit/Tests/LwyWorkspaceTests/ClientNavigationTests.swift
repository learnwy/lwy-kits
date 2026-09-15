import Testing
@testable import LwyWorkspace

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
