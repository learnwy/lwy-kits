import SwiftUI

/// One sub-feature of a page: a tab when the page has two or more.
public struct LwyPageSection: Identifiable {
    /// Stable id, persisted as the page's selection and used in accessibility identifiers.
    public let id: String
    /// The tab's title, in the product's wording.
    public let title: Text
    let content: @MainActor () -> AnyView

    /// - Parameters:
    ///   - id: A stable id, unique within the page.
    ///   - title: The tab's title.
    ///   - content: The section's view; only the selected section is built.
    public init(id: String, title: Text, @ViewBuilder content: @escaping @MainActor () -> some View) {
        self.id = id
        self.title = title
        self.content = { AnyView(content()) }
    }
}

/// What a page shows for its sections. This is the page rule in one place: two or more sections
/// show a tab picker and the selected section; exactly one renders directly with no picker.
public enum LwyPageLayout: Equatable, Sendable {
    /// No sections: nothing below the actions.
    case empty
    /// One section, shown directly.
    case single(id: String)
    /// Two or more sections behind a picker, with the one shown.
    case tabbed(ids: [String], selected: String)

    /// - Parameters:
    ///   - sectionIDs: The page's section ids, in order.
    ///   - selection: The stored or bound selection; a missing or unknown id selects the first
    ///     section, and a single section ignores it.
    public init(sectionIDs: [String], selection: String?) {
        guard let first = sectionIDs.first else {
            self = .empty
            return
        }
        guard sectionIDs.count >= 2 else {
            self = .single(id: first)
            return
        }
        let selected = selection.flatMap { sectionIDs.contains($0) ? $0 : nil } ?? first
        self = .tabbed(ids: sectionIDs, selected: selected)
    }

    /// The section to show, if any.
    public var shownID: String? {
        switch self {
        case .empty: nil
        case let .single(id): id
        case let .tabbed(_, selected): selected
        }
    }
}

/// Storage keys and accessibility identifiers of a page frame, derived from the feature id.
public enum LwyPageFrameIdentity {
    /// The `SceneStorage` key of a feature's selected section.
    public static func storageKey(feature: String) -> String {
        "lwy.page.\(feature).section"
    }

    /// The section picker, matching the settings page's `settings.sections`.
    public static func sections(feature: String) -> String {
        "\(feature).sections"
    }

    /// The content of one section.
    public static func section(feature: String, id: String) -> String {
        "\(feature).section.\(id)"
    }

    /// The page's actions.
    public static func actions(feature: String) -> String {
        "\(feature).actions"
    }
}
