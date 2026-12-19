import LwyDesign
import SwiftUI

/// Control for no_raw_sf_symbol: views draw semantic icons through `AppIcon`.
struct IconControlView: View {
    var body: some View {
        HStack(spacing: LwyTokens.Space.step2) {
            AppIcon.search.image
            Label(verbatim: "lwy", systemImage: AppIcon.check.systemImage)
        }
    }
}
