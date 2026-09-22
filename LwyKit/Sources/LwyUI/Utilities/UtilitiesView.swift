import SwiftUI
import LwyCore
import LwyI18n

/// Offline tools keep input only in this view's memory.
public struct UtilitiesView: View {
    @State private var tool = Tool.color
    @State private var colorSource = "#6750A4"
    @State private var jsonSource = ""
    @State private var deepJSON = true
    @State private var autoFixJSON = true
    @State private var jsonResult: UtilityJSON?
    @State private var jsonError: UtilityJSONError?
    @State private var dateSource = ""
    @State private var dateMode = UtilityDateInput.iso

    private enum Tool: CaseIterable { case color, json, date }

    public init() {}

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(L.key("utilities.title")).font(.largeTitle.bold())
                    Text(L.key("utilities.offline")).font(.callout).foregroundStyle(.secondary)
                }
                Picker(selection: $tool) {
                    Text(L.key("utilities.color")).tag(Tool.color)
                    Text(L.key("utilities.json")).tag(Tool.json)
                    Text(L.key("utilities.date")).tag(Tool.date)
                } label: { Text(L.key("utilities.tool")) }
                .pickerStyle(.segmented)

                switch tool {
                case .color: UtilityColorView(source: $colorSource)
                case .json:
                    UtilityJSONView(source: $jsonSource, deep: $deepJSON, autoFix: $autoFixJSON, result: $jsonResult, error: $jsonError)
                case .date: UtilityDateView(source: $dateSource, mode: $dateMode)
                }
            }
            .padding(20)
            .frame(maxWidth: 1000, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
    }
}
