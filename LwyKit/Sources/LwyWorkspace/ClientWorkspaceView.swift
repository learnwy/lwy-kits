import LwyDesign
import LwyI18n
import SwiftUI

/// A stable content host with independently configurable sidebar and top navigation.
/// Layout and locale changes never replace the selected feature's identity.
@MainActor
public struct ClientWorkspaceView: View {
    private let baseFeatures: [ClientFeature]
    private let catalog: ClientFeatureCatalog
    private let hostsExtensions: Bool
    private let connectionPlacement: ClientConnectionPlacement
    @Binding private var requestedFeature: String?
    @State private var session: ClientSession
    @State private var navigation: ClientNavigation
    @State private var showConnection = false
    @State private var showAppearance = false
    @AppStorage(AppLayout.storageKey) private var layoutValue = AppLayout.workspace.rawValue
    @Environment(\.appPalette) private var palette
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.locale) private var locale

    /// `catalog` is the product's feature catalog; it owns the group and order of every id it
    /// names. With `hostsExtensions`, the extensions the connected daemon lists are registered
    /// beside `features` at runtime (lwy arch/21); a compiled feature keeps its id when both
    /// name it. `credentials` is where the session keeps its connection between launches; the
    /// default keeps nothing. `connectionPlacement` says where the connection form lives: a
    /// header sheet, or the product's settings feature, which then embeds
    /// ``ClientConnectionSettings``.
    public init(features: [ClientFeature], catalog: ClientFeatureCatalog,
                requestedFeature: Binding<String?> = .constant(nil), hostsExtensions: Bool = true,
                credentials: ClientCredentialStore = NoCredentialStore(),
                connectionPlacement: ClientConnectionPlacement = .sheet) {
        let registry = try? ClientFeatureRegistry(features: features, catalog: catalog)
        let aliases = registry?.aliases ?? [:]
        baseFeatures = features
        self.catalog = catalog
        self.hostsExtensions = hostsExtensions
        self.connectionPlacement = connectionPlacement
        _requestedFeature = requestedFeature
        _session = State(initialValue: ClientSession(featureAliases: aliases, credentials: credentials))
        _navigation = State(initialValue: ClientNavigation(selection: registry?.initialSelection, aliases: aliases))
    }

    /// The compiled features plus the hosted ones the daemon listed, validated together.
    private var registry: ClientFeatureRegistry? {
        try? ClientFeatureRegistry(features: baseFeatures + hostedFeatures, catalog: catalog)
    }

    /// The daemon's features minus the ids the compiled ones own, former ids included, so a
    /// registry entry can never make the whole registration invalid.
    private var hostedFeatures: [ClientFeature] {
        guard hostsExtensions else { return [] }
        let compiled = Set(baseFeatures.flatMap { [$0.id] + $0.aliases })
        return session.attachment(ExtensionHostAttachment.self).features.filter { !compiled.contains($0.id) }
    }

    public var body: some View {
        GeometryReader { geometry in
            let sidebar = (AppLayout(rawValue: layoutValue) ?? .workspace) == .workspace && geometry.size.width >= 700
            VStack(spacing: 0) {
                header
                topNavigation
                    .frame(height: sidebar ? 0 : nil)
                    .clipped()
                    .accessibilityHidden(sidebar)
                HStack(spacing: 0) {
                    sidebarNavigation
                        .frame(width: sidebar ? 236 : 0)
                        .clipped()
                        .accessibilityHidden(!sidebar)
                    VStack(alignment: .leading, spacing: 0) {
                        featureHeading
                        Divider()
                        if let notice = currentConnectionNotice {
                            WorkspaceConnectionNotice(notice: notice, placement: connectionPlacement,
                                                      open: openConnectionSettings)
                            Divider()
                        }
                        selectedFeature
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                    }
                    .background(palette.surface(colorScheme: colorScheme))
                    .clipShape(RoundedRectangle(cornerRadius: LwyTokens.Radius.lg))
                    .overlay(
                        RoundedRectangle(cornerRadius: LwyTokens.Radius.lg)
                            .strokeBorder(.primary.opacity(0.06))
                    )
                    .padding(sidebar ? [.trailing, .bottom] : [.horizontal, .bottom], LwyTokens.Space.step4)
                }
            }
            .background(palette.canvas(colorScheme: colorScheme))
        }
        .sheet(isPresented: $showConnection) { ClientConnectionView(session: session) }
        .sheet(isPresented: $showAppearance) { WorkspaceAppearanceSheet() }
        .onAppear(perform: selectRequestedFeature)
        .onChange(of: requestedFeature) { _, _ in selectRequestedFeature() }
        .task(id: session.generation) {
            if hostsExtensions, session.connected {
                await session.attachment(ExtensionHostAttachment.self).refresh()
            }
            // A selected hosted feature this connection no longer lists has no page to show;
            // land on the first feature instead of an empty content host.
            guard !Task.isCancelled, navigation.selection != nil, selected == nil else { return }
            navigation.select(registry?.initialSelection, session: session)
        }
        .confirmationDialog(Text(L.key("workspace.discardTitle")), isPresented: $navigation.requiresConfirmation,
                            titleVisibility: .visible) {
            Button(role: .destructive) { navigation.confirmDiscard(session: session) }
                label: { Text(L.key("workspace.discard")) }
            Button(role: .cancel) { navigation.cancel() }
                label: { Text(L.key("workspace.keepEditing")) }
        } message: { Text(L.key("workspace.discardHint")) }
    }

    private var header: some View {
        HStack(spacing: LwyTokens.Space.step3) {
            AppIcon.menuBar.image.font(.title2).foregroundStyle(palette.accent(colorScheme: colorScheme))
            Text(verbatim: "lwy").font(.system(.title2, design: .rounded, weight: .bold))
            Text(L.key("workspace.tagline")).font(.caption).foregroundStyle(.secondary).lineLimit(1)
            Spacer(minLength: 8)
            Button { showAppearance = true } label: { AppIcon.palette.image }
                .accessibilityLabel(Text(L.key("settings.personalize")))
                .help(Text(L.key("settings.personalize")))
            // With the form in Settings the connection is configured once there; the header
            // keeps no entry for it, and the notice below the heading leads there when needed.
            if connectionPlacement == .sheet {
                Button { showConnection = true } label: {
                    (session.connected ? AppIcon.network : AppIcon.networkOffline).image
                }
                .accessibilityLabel(Text(L.key("workspace.connection")))
                .help(Text(L.key("workspace.connection")))
            }
        }
        .buttonStyle(.borderless)
        .padding(.horizontal, 22)
        .padding(.vertical, 18)
    }

    private var sidebarNavigation: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: LwyTokens.Space.step6) {
                ForEach(registry?.groups ?? [], id: \.self) { group in
                    if let features = registry?.features(in: group) {
                        VStack(alignment: .leading, spacing: 5) {
                            Label { Text(groupTitle(group)) }
                                icon: { groupIcon(group).image }
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.secondary)
                                .padding(.horizontal, LwyTokens.Space.step3)
                                .padding(.bottom, 6)
                            ForEach(features) { feature in
                                featureButton(feature)
                            }
                        }
                    }
                }
                // A registry fetch that failed used to be silent: the hosted features just
                // never appeared. Say so where they would have been listed.
                if hostsExtensions, let failure = session.attachment(ExtensionHostAttachment.self).failure {
                    Label { Text(L.key("workspace.extensionRegistryFailed")) } icon: { AppIcon.warning.image }
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .padding(.horizontal, LwyTokens.Space.step3)
                        .help(Text(verbatim: failure))
                        .accessibilityIdentifier("workspace.extensionRegistryFailed")
                }
            }
            .padding(.horizontal, LwyTokens.Space.step3)
            .padding(.bottom, LwyTokens.Space.step5)
        }
        .frame(maxHeight: .infinity, alignment: .top)
    }

    private var topNavigation: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: LwyTokens.Space.step2) {
                ForEach((registry?.groups ?? []).filter { $0 != .workspace }, id: \.self) { group in
                    if let features = registry?.features(in: group) {
                        Menu {
                            ForEach(features) { feature in
                                Button { navigation.select(feature.id, session: session) } label: {
                                    Label(feature.title(locale: locale), systemImage: feature.systemImage)
                                }
                                .accessibilityIdentifier("workspace.feature.\(feature.id)")
                            }
                        } label: {
                            Label { Text(groupTitle(group)) } icon: { groupIcon(group).image }
                                .font(.callout.weight(.semibold)).padding(10)
                        }
                        .menuStyle(.borderlessButton)
                        .fixedSize()
                        .accessibilityIdentifier("workspace.\(group.rawValue)")
                    }
                }
                // Legacy string registrations stay directly selectable, after the catalog groups.
                ForEach(registry?.features(in: .workspace) ?? []) { feature in
                    featureButton(feature)
                }
            }
            .padding(.horizontal, LwyTokens.Space.step4)
            .padding(.bottom, LwyTokens.Space.step3)
        }
        .accessibilityIdentifier("workspace.navigation")
    }

    private var featureHeading: some View {
        HStack(spacing: LwyTokens.Space.step3) {
            if let feature = selected {
                Image(systemName: feature.systemImage).foregroundStyle(palette.accent(colorScheme: colorScheme))
                Text(feature.title(locale: locale)).font(.title3.weight(.semibold))
                Spacer()
                if feature.group == .tools {
                    Text(L.key("workspace.localOnly"))
                        .font(.caption).foregroundStyle(.secondary)
                }
            }
        }
        .padding(LwyTokens.Space.step5)
    }

    @ViewBuilder private var selectedFeature: some View {
        if registry == nil {
            ContentUnavailableView {
                Label { Text(L.key("workspace.invalidRegistration")) } icon: { AppIcon.warning.image }
            } description: { Text(L.key("workspace.invalidRegistrationHint")) }
        } else if let feature = selected {
            // Registered features retain the native navigation and toolbar host contract.
            NavigationStack {
                feature.content(session)
            }
            .id(feature.refreshesWithConnection ? "\(feature.id)-\(session.generation)" : feature.id)
        } else {
            ContentUnavailableView {
                Label { Text(L.key("workspace.selectFeature")) } icon: { AppIcon.grid.image }
            }
        }
    }

    private var selected: ClientFeature? {
        registry?.features.first { $0.id == navigation.selection }
    }

    private func selectRequestedFeature() {
        guard let requested = requestedFeature,
              let id = registry?.canonicalID(for: requested) else { return }
        requestedFeature = nil
        navigation.select(id, session: session)
    }

    private func featureButton(_ feature: ClientFeature) -> some View {
        Button { navigation.select(feature.id, session: session) } label: {
            Label(feature.title(locale: locale), systemImage: feature.systemImage)
                .font(.callout.weight(navigation.selection == feature.id ? .semibold : .regular))
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, LwyTokens.Space.step3).padding(.vertical, 10)
                .background(navigation.selection == feature.id ? palette.accent.opacity(0.13) : .clear,
                            in: RoundedRectangle(cornerRadius: 9))
                .foregroundStyle(navigation.selection == feature.id ? palette.accent(colorScheme: colorScheme) : .primary)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("workspace.feature.\(feature.id)")
        .accessibilityAddTraits(navigation.selection == feature.id ? .isSelected : [])
    }
}

/// Each navigation group's heading and icon.
extension ClientWorkspaceView {
    private func groupTitle(_ group: ClientFeatureGroup) -> LocalizedStringResource {
        switch group {
        case .workspace: L.key("layout.workspace")
        case .manage: L.key("workspace.manage")
        case .learn: L.key("workspace.learn")
        case .work: L.key("workspace.work")
        case .runtime: L.key("workspace.runtime")
        case .tools: L.key("workspace.tools")
        case .device: L.key("workspace.device")
        case .research: L.key("workspace.research")
        }
    }

    private func groupIcon(_ group: ClientFeatureGroup) -> AppIcon {
        switch group {
        case .workspace: .grid
        case .manage: .settings
        case .learn: .learn
        case .work: .document
        case .runtime: .events
        case .tools: .tools
        case .device: .computer
        case .research: .search
        }
    }
}

/// The connection notice and where its button leads.
extension ClientWorkspaceView {
    private var currentConnectionNotice: ConnectionNotice? {
        guard let feature = selected else { return nil }
        return ConnectionNotice.current(
            connected: session.connected,
            refused: hostsExtensions && session.attachment(ExtensionHostAttachment.self).credentialRefused,
            featureNeedsConnection: feature.refreshesWithConnection
        )
    }

    /// Shows the connection form where the product placed it; a settings placement without a
    /// registered settings feature still gets the sheet, so the user is never left without one.
    private func openConnectionSettings() {
        let settings = registry?.features.contains { $0.id == ShellFeatures.settingsID } == true
        guard connectionPlacement == .settingsFeature, settings else {
            showConnection = true
            return
        }
        session.requestConnectionSettings()
        navigation.select(ShellFeatures.settingsID, session: session)
    }
}
