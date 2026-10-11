import LwyDesign
import LwyI18n
import SwiftUI
#if os(macOS)
import AppKit
#else
import UIKit
#endif

struct UtilityOutput: View {
    @Environment(\.locale) private var locale
    let label: String
    let value: String
    /// When present, a small tag that reveals `exactValue` (rounded display).
    var tag: String?
    var exactValue: String?
    @State private var tagOpen = false

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(label).font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                if let tag {
                    Button {
                        tagOpen.toggle()
                    } label: {
                        Text(tag).font(.caption2.weight(.medium))
                            .padding(.horizontal, 5).padding(.vertical, 1)
                            .overlay(Capsule().stroke(.secondary.opacity(0.4)))
                    }
                    .buttonStyle(.borderless)
                    .popover(isPresented: $tagOpen) {
                        Text(exactValue ?? value)
                            .font(.system(.caption, design: .monospaced))
                            .padding(10)
                            .textSelection(.enabled)
                            #if os(macOS)
                            .presentationCompactAdaptation(.popover)
                            #endif
                    }
                    #if os(macOS)
                    .help(exactValue ?? value)
                    #endif
                }
                Spacer()
                UtilityCopyButton(value: exactValue ?? value)
                    .accessibilityLabel(L.string("utilities.copy", locale: locale) + " " + label)
            }
            Text(value).font(.system(.body, design: .monospaced)).textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(LwyTokens.Space.step3)
        .background(.quaternary.opacity(0.4), in: RoundedRectangle(cornerRadius: 10))
    }
}

struct UtilityCopyButton: View {
    @Environment(\.locale) private var locale
    let value: String
    @State private var copied = false

    var body: some View {
        Button {
            #if os(macOS)
            NSPasteboard.general.clearContents()
            copied = NSPasteboard.general.setString(value, forType: .string)
            #else
            UIPasteboard.general.string = value
            copied = true
            #endif
        } label: {
            Label {
                Text(L.key(copied ? "utilities.copied" : "utilities.copy"))
            } icon: { (copied ? AppIcon.check : AppIcon.copy).image }
        }
        .buttonStyle(.borderless)
        .font(.caption)
        .onChange(of: value) { copied = false }
    }
}
