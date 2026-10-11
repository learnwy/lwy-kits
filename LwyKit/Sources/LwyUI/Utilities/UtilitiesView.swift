import LwyCore
import LwyDesign
import LwyI18n
import SwiftUI

/// Standalone tools workspace. App shells register each DeveloperTool as a submenu.
public struct UtilitiesView: View {
    @State private var tool = DeveloperTool.color
    @State private var drafts = UtilitiesDrafts()
    public init() {}
    public var body: some View {
        VStack(spacing: 0) {
            Picker(selection: $tool) {
                ForEach(DeveloperTool.allCases) { tool in Text(tool.title).tag(tool) }
            } label: { Text(L.key("utilities.tool")) }
                .padding()
            UtilityToolView(tool: tool, drafts: drafts)
        }
    }
}

public struct UtilityToolView: View {
    private let tool: DeveloperTool
    @State private var drafts: UtilitiesDrafts
    @Environment(\.appPalette) private var palette
    @Environment(\.colorScheme) private var colorScheme

    public init(tool: DeveloperTool, drafts: UtilitiesDrafts) {
        self.tool = tool
        _drafts = State(initialValue: drafts)
    }

    public init(tool: DeveloperTool) {
        self.init(tool: tool, drafts: UtilitiesDrafts())
    }

    public var body: some View {
        @Bindable var drafts = drafts
        ScrollView {
            VStack(alignment: .leading, spacing: 22) {
                HStack(alignment: .top, spacing: 14) {
                    tool.icon.image.font(.title2).foregroundStyle(palette.accent(colorScheme: colorScheme))
                        .frame(width: 48, height: 48)
                        .background(palette.accent.opacity(0.12), in: RoundedRectangle(cornerRadius: 14))
                    VStack(alignment: .leading, spacing: 5) {
                        Text(tool.title).font(.largeTitle.bold())
                        Text(L.key("utilities.offline")).font(.callout).foregroundStyle(.secondary)
                    }
                }
                Group {
                    switch tool {
                    case .color: UtilityColorView(source: $drafts.colorSource)
                    case .json: UtilityJSONView(draft: drafts.json)
                    case .date: UtilityDateView(source: $drafts.dateSource, mode: $drafts.dateMode)
                    case .base64: UtilityBase64View(draft: drafts.base64)
                    case .url: UtilityURLView(draft: drafts.url)
                    case .hash: UtilityHashView(draft: drafts.hash, algorithm: $drafts.hashAlgorithm)
                    case .uuid: UtilityUUIDView(draft: drafts.uuid, count: $drafts.uuidCount)
                    case .text: UtilityTextView(draft: drafts.text)
                    }
                }
                .padding(LwyTokens.Space.step5)
                .background(palette.surface(colorScheme: colorScheme), in: RoundedRectangle(cornerRadius: 18))
                .overlay(RoundedRectangle(cornerRadius: 18).stroke(.primary.opacity(0.06)))
            }
            .padding(LwyTokens.Space.step5)
            .frame(maxWidth: 1100, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .background(palette.canvas(colorScheme: colorScheme))
        .tint(palette.accent(colorScheme: colorScheme))
    }
}
