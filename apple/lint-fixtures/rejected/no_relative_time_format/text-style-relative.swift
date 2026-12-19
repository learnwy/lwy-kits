import SwiftUI

/// Rejected fixture (no_relative_time_format): a relative Text style counts from the device clock.
struct Ago: View {
    let date: Date

    var body: some View {
        Text(date, style: .relative)
    }
}
