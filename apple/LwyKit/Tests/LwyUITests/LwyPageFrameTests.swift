import LwyUI
import Testing

@Suite("Page frame shows tabs only for two or more sections")
struct LwyPageFrameTests {
    @Test("No sections show nothing, and one section shows directly without a picker")
    func fewSections() {
        #expect(LwyPageLayout(sectionIDs: [], selection: "any") == .empty)
        #expect(LwyPageLayout(sectionIDs: [], selection: nil).shownID == nil)
        #expect(LwyPageLayout(sectionIDs: ["jobs"], selection: nil) == .single(id: "jobs"))
        // A stale selection from a page that used to have tabs is ignored.
        #expect(LwyPageLayout(sectionIDs: ["jobs"], selection: "history") == .single(id: "jobs"))
    }

    @Test("Two or more sections show a picker with the selected section")
    func tabbed() {
        let ids = ["general", "capture", "clipboard"]
        #expect(LwyPageLayout(sectionIDs: ids, selection: "capture") == .tabbed(ids: ids, selected: "capture"))
        #expect(LwyPageLayout(sectionIDs: ids, selection: "capture").shownID == "capture")
        #expect(LwyPageLayout(sectionIDs: Array(ids.prefix(2)), selection: nil) == .tabbed(ids: ["general", "capture"], selected: "general"))
    }

    @Test("A missing or unknown selection falls back to the first section")
    func fallback() {
        let ids = ["summary", "events"]
        #expect(LwyPageLayout(sectionIDs: ids, selection: nil).shownID == "summary")
        #expect(LwyPageLayout(sectionIDs: ids, selection: "").shownID == "summary")
        #expect(LwyPageLayout(sectionIDs: ids, selection: "removed").shownID == "summary")
    }

    @Test("Selection storage and accessibility identifiers are keyed by the feature")
    func identity() {
        #expect(LwyPageFrameIdentity.storageKey(feature: "settings") == "lwy.page.settings.section")
        #expect(LwyPageFrameIdentity.storageKey(feature: "settings") != LwyPageFrameIdentity.storageKey(feature: "history"))
        #expect(LwyPageFrameIdentity.sections(feature: "settings") == "settings.sections")
        #expect(LwyPageFrameIdentity.section(feature: "settings", id: "capture") == "settings.section.capture")
        #expect(LwyPageFrameIdentity.actions(feature: "settings") == "settings.actions")
    }
}
