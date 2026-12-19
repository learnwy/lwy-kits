import LwyDesign
import SwiftUI

/// Semantic status tone shared across bento cards, metric tiles, and status badges.
public enum LwyStatusTone: Equatable, Sendable {
    case ok, warn, crit, info

    public var roles: (ink: TokenRole, fill: TokenRole) {
        switch self {
        case .ok: (.ok, .okSoft)
        case .warn: (.warn, .warnSoft)
        case .crit: (.crit, .critSoft)
        case .info: (.info, .infoSoft)
        }
    }

    public static func deviceState(_ state: String) -> Self {
        switch state {
        case "running", "online": .ok
        case "revoked": .crit
        case "capability_degraded", "location_mismatch", "pairing_pending": .warn
        default: .info
        }
    }
}

/// Token-backed content panel shared across macOS, iOS, tvOS, and visionOS surfaces.
public struct LwySurfaceCard<Content: View>: View {
    @Environment(\.appPalette) private var palette
    @Environment(\.colorScheme) private var scheme
    @ViewBuilder private var content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        let shape = RoundedRectangle(cornerRadius: LwyTokens.Radius.lg, style: .continuous)
        VStack(alignment: .leading, spacing: LwyTokens.Space.step3) {
            content
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        #if os(tvOS)
        .padding(LwyTokens.Space.step8)
        #else
        .padding(LwyTokens.Space.step4)
        #endif
        #if os(visionOS)
        .glassBackgroundEffect(in: shape)
        #else
        .background(LwyTokens.color(.panel, palette: palette, scheme: scheme), in: shape)
        .overlay {
            shape.strokeBorder(.token(.border, palette: palette), lineWidth: 1)
                .allowsHitTesting(false)
        }
        #endif
    }
}

/// Compact rounded KPI / metric tile with semantic icon, monospaced value, and localized label.
public struct LwyKpiTile: View {
    @Environment(\.appPalette) private var palette
    public let icon: AppIcon
    public let value: String
    public let label: LocalizedStringResource
    public var detail: String?
    public var tone: LwyStatusTone?

    public init(
        icon: AppIcon,
        value: String,
        label: LocalizedStringResource,
        detail: String? = nil,
        tone: LwyStatusTone? = nil
    ) {
        self.icon = icon
        self.value = value
        self.label = label
        self.detail = detail
        self.tone = tone
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: LwyTokens.Space.step2) {
            icon.image
                .foregroundStyle(.token(tone?.roles.ink ?? .accent, palette: palette))
                .accessibilityHidden(true)
            Text(verbatim: value)
                .font(.system(.title, design: .rounded, weight: .semibold))
                .monospacedDigit()
                .lineLimit(1)
                .minimumScaleFactor(0.65)
            Text(label)
                .font(.subheadline)
                .foregroundStyle(.token(.fgMuted, palette: palette))
            if let detail {
                Text(verbatim: detail)
                    .font(.caption)
                    .foregroundStyle(.token(.fgMuted, palette: palette))
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(LwyTokens.Space.step4)
        .background(
            .token(tone?.roles.fill ?? .accentSoft, palette: palette),
            in: RoundedRectangle(cornerRadius: LwyTokens.Radius.lg)
        )
        .foregroundStyle(.token(tone?.roles.ink ?? .fg, palette: palette))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(label))
        .accessibilityValue(
            Text(verbatim: [value, detail].compactMap(\.self).joined(separator: ", "))
        )
    }
}

/// Shared alias for cross-platform stat tiles (`LwyKpiTile`).
public typealias LwyStatTile = LwyKpiTile

/// Pill-shaped semantic status indicator with a leading dot.
public struct LwyStatusBadge: View {
    @Environment(\.appPalette) private var palette
    public let label: LocalizedStringResource
    public let tone: LwyStatusTone

    public init(_ label: LocalizedStringResource, tone: LwyStatusTone) {
        self.label = label
        self.tone = tone
    }

    public var body: some View {
        let roles = tone.roles
        HStack(spacing: LwyTokens.Space.step1) {
            Circle().frame(width: 6, height: 6).accessibilityHidden(true)
            Text(label).font(.caption.weight(.semibold))
        }
        .padding(.horizontal, LwyTokens.Space.step2)
        .padding(.vertical, LwyTokens.Space.step1)
        .foregroundStyle(.token(roles.ink, palette: palette))
        .background(.token(roles.fill, palette: palette), in: Capsule())
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityElement(children: .combine)
    }
}

/// Unified centered empty-state view for sections or lists without records.
public struct LwyEmptyState: View {
    @Environment(\.appPalette) private var palette
    public let icon: AppIcon
    public let title: LocalizedStringResource
    public var message: LocalizedStringResource?

    public init(
        icon: AppIcon,
        title: LocalizedStringResource,
        message: LocalizedStringResource? = nil
    ) {
        self.icon = icon
        self.title = title
        self.message = message
    }

    public var body: some View {
        VStack(spacing: LwyTokens.Space.step3) {
            icon.image
                .font(.title2.weight(.semibold))
                .foregroundStyle(.token(.fgMuted, palette: palette))
            Text(title)
                .font(.headline)
                .foregroundStyle(.token(.fg, palette: palette))
            if let message {
                Text(message)
                    .font(.subheadline)
                    .foregroundStyle(.token(.fgMuted, palette: palette))
                    .multilineTextAlignment(.center)
            }
        }
        .frame(maxWidth: .infinity)
        .padding(LwyTokens.Space.step6)
        .accessibilityElement(children: .combine)
    }
}
