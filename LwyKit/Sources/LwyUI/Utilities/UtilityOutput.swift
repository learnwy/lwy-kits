import SwiftUI
import LwyI18n
#if os(macOS)
import AppKit
#else
import UIKit
#endif

struct UtilityOutput: View {
    let label: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(label).font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                Spacer()
                UtilityCopyButton(value: value)
                    .accessibilityLabel(L.string("utilities.copy") + " " + label)
            }
            Text(value).font(.system(.body, design: .monospaced)).textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(12)
        .background(.quaternary.opacity(0.4), in: RoundedRectangle(cornerRadius: 10))
    }
}

struct UtilityCopyButton: View {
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
            } icon: { Image(systemName: copied ? "checkmark" : "doc.on.doc") }
        }
        .buttonStyle(.borderless)
        .font(.caption)
        .onChange(of: value) { copied = false }
    }
}
