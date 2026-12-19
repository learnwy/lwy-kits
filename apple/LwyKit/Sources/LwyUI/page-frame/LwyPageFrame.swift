import LwyDesign
import SwiftUI

/// The frame every native page shares: menu item → page → a tab picker only when the page has
/// two or more sub-features → content. It draws no title: the workspace shell's feature heading
/// already names the page, so the frame starts with the picker and the actions.
///
/// The selected section is the bound `selection` when one is passed; otherwise it persists per
/// feature in `SceneStorage` (``LwyPageFrameIdentity/storageKey(feature:)``). A missing or
/// unknown id selects the first section (``LwyPageLayout``).
public struct LwyPageFrame<Actions: View>: View {
    private let feature: String
    private let label: Text
    private let sections: [LwyPageSection]
    private let selection: Binding<String>?
    private let actions: Actions
    @SceneStorage private var storedSelection: String

    /// - Parameters:
    ///   - feature: The feature id; it keys the stored selection and the accessibility identifiers.
    ///   - label: The accessible name of the section picker (usually the feature title); it is not
    ///     drawn, so the shell's heading stays the only title.
    ///   - sections: The page's sub-features, in order.
    ///   - selection: The selected section id, when the caller owns it.
    ///   - actions: Controls at the trailing end of the picker row.
    public init(
        feature: String,
        label: Text,
        sections: [LwyPageSection],
        selection: Binding<String>? = nil,
        @ViewBuilder actions: () -> Actions
    ) {
        self.feature = feature
        self.label = label
        self.sections = sections
        self.selection = selection
        self.actions = actions()
        _storedSelection = SceneStorage(wrappedValue: "", LwyPageFrameIdentity.storageKey(feature: feature))
    }

    public var body: some View {
        let layout = LwyPageLayout(sectionIDs: sections.map(\.id), selection: currentSelection)
        VStack(alignment: .leading, spacing: LwyTokens.Space.step4) {
            if case let .tabbed(_, selected) = layout {
                HStack(spacing: LwyTokens.Space.step3) {
                    picker(selected: selected)
                    Spacer(minLength: 0)
                    actionsView
                }
                .padding(.horizontal, LwyTokens.Space.step5)
                .padding(.top, LwyTokens.Space.step3)
            } else if Actions.self != EmptyView.self {
                HStack {
                    Spacer(minLength: 0)
                    actionsView
                }
                .padding(.horizontal, LwyTokens.Space.step5)
                .padding(.top, LwyTokens.Space.step3)
            }
            if let id = layout.shownID, let section = sections.first(where: { $0.id == id }) {
                section.content()
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                    .accessibilityElement(children: .contain)
                    .accessibilityIdentifier(LwyPageFrameIdentity.section(feature: feature, id: id))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private var currentSelection: String? {
        if let selection { return selection.wrappedValue }
        return storedSelection.isEmpty ? nil : storedSelection
    }

    private func select(_ id: String) {
        if let selection {
            selection.wrappedValue = id
        } else {
            storedSelection = id
        }
    }

    private func picker(selected: String) -> some View {
        Picker(selection: Binding(get: { selected }, set: { select($0) })) {
            ForEach(sections) { section in
                section.title.tag(section.id)
            }
        } label: { label }
            .pickerStyle(.segmented)
            .labelsHidden()
            .fixedSize()
            .accessibilityIdentifier(LwyPageFrameIdentity.sections(feature: feature))
    }

    private var actionsView: some View {
        actions.accessibilityIdentifier(LwyPageFrameIdentity.actions(feature: feature))
    }
}

public extension LwyPageFrame where Actions == EmptyView {
    /// A page frame without actions.
    init(feature: String, label: Text, sections: [LwyPageSection], selection: Binding<String>? = nil) {
        self.init(feature: feature, label: label, sections: sections, selection: selection) { EmptyView() }
    }
}
