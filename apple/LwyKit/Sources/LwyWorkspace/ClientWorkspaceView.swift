import LwyDaemon
import LwyDesign
import LwyI18n
import SwiftUI

/// The workspace as the system's three-column split view: menu groups | the group's features |
/// the selected feature's page. Columns collapse on their own as the window narrows (and into a
/// stack on iPhone); the focus layout starts with the page alone. Layout, column, and locale
/// changes never replace the selected feature's identity.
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
    /// The group whose features the middle column lists; it follows the selected feature until
    /// the user browses another group, and browsing alone never changes the page.
    @State private var browsedGroup: ClientFeatureGroup?
    @State private var columns: NavigationSplitViewVisibility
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
        _columns = State(initialValue: .all)
    }

    /// The workspace layout lets the split view show what fits; focus starts on the page alone.
    private static func columns(for layout: AppLayout) -> NavigationSplitViewVisibility {
        layout == .focus ? .detailOnly : .all
    }

    /// The compiled features plus the hosted ones the daemon listed, validated together and
    /// placed by the daemon's menu.
    private var registry: ClientFeatureRegistry? {
        let menu = hostsExtensions ? session.attachment(ExtensionHostAttachment.self).menu : nil
        return try? ClientFeatureRegistry(features: baseFeatures + hostedFeatures, catalog: catalog, menu: menu)
    }

    /// The daemon's features minus the ids the compiled ones own, former ids included, so a
    /// registry entry can never make the whole registration invalid.
    private var hostedFeatures: [ClientFeature] {
        guard hostsExtensions else { return [] }
        let compiled = Set(baseFeatures.flatMap { [$0.id] + $0.aliases })
        return session.attachment(ExtensionHostAttachment.self).features.filter { !compiled.contains($0.id) }
    }

    public var body: some View {
        NavigationSplitView(columnVisibility: $columns) {
            groupColumn
                .navigationSplitViewColumnWidth(min: 150, ideal: 180, max: 240)
        } content: {
            featureColumn
                .navigationSplitViewColumnWidth(min: 180, ideal: 220, max: 300)
        } detail: {
            pageColumn
        }
        .tint(palette.accent(colorScheme: colorScheme))
        .sheet(isPresented: $showConnection) { ClientConnectionView(session: session) }
        .sheet(isPresented: $showAppearance) { WorkspaceAppearanceSheet() }
        .onAppear(perform: selectRequestedFeature)
        .onChange(of: layoutValue) { _, value in
            columns = Self.columns(for: AppLayout(rawValue: value) ?? .workspace)
        }
        .onChange(of: navigation.selection) { _, _ in browsedGroup = nil }
        .onChange(of: hostsExtensions ? session.attachment(ExtensionHostAttachment.self).requestedFeature : nil) { _, requested in
            let host = session.attachment(ExtensionHostAttachment.self)
            host.requestedFeature = nil
            guard let requested, let id = registry?.canonicalID(for: requested) else { return }
            navigation.select(id, session: session)
        }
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
        .confirmationDialog(Text(L.key(.workspaceDiscardTitle)), isPresented: $navigation.requiresConfirmation,
                            titleVisibility: .visible) {
            Button(role: .destructive) { navigation.confirmDiscard(session: session) }
                label: { Text(L.key(.workspaceDiscard)) }
            Button(role: .cancel) { navigation.cancel() }
                label: { Text(L.key(.workspaceKeepEditing)) }
        } message: { Text(L.key(.workspaceDiscardHint)) }
    }

    /// The group the middle column lists: the browsed one, else the selected feature's.
    private var shownGroup: ClientFeatureGroup? {
        browsedGroup ?? selected?.group
    }

    /// Column 1: the menu groups.
    private var groupColumn: some View {
        List(selection: Binding(get: { shownGroup }, set: { browsedGroup = $0 })) {
            ForEach(registry?.groups ?? [], id: \.self) { group in
                Label { Text(groupTitle(group)) } icon: { groupIcon(group).image }
                    .tag(group)
                    .accessibilityIdentifier("workspace.\(group.rawValue)")
            }
        }
        .listStyle(.sidebar)
        .navigationTitle(Text(verbatim: "lwy"))
        .accessibilityIdentifier("workspace.navigation")
    }

    /// Column 2: the shown group's features. Choosing one goes through the navigation model,
    /// so an editor with unsaved changes still asks before it is replaced.
    private var featureColumn: some View {
        List(selection: Binding(get: { navigation.selection },
                                set: { navigation.select($0, session: session) })) {
            ForEach(shownGroup.flatMap { registry?.features(in: $0) } ?? []) { feature in
                Label { featureTitle(feature) } icon: { feature.icon.image }
                    .tag(feature.id as String?)
                    .accessibilityIdentifier("workspace.feature.\(feature.id)")
            }
            // A registry fetch that failed used to be silent: the hosted features just never
            // appeared. Say so where they would have been listed; the cause is logged as a code
            // and its text never reaches the screen.
            if hostsExtensions, session.attachment(ExtensionHostAttachment.self).failure != nil {
                Label { Text(L.key(.workspaceExtensionRegistryFailed)) } icon: { AppIcon.warning.image }
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .selectionDisabled()
                    .accessibilityIdentifier("workspace.extensionRegistryFailed")
            }
        }
        .navigationTitle(shownGroup.map { Text(groupTitle($0)) } ?? Text(verbatim: "lwy"))
    }

    /// A feature's title in the app's language, with the menu's boundary badge beside it when
    /// two items of the group share that title.
    private func featureTitle(_ feature: ClientFeature) -> some View {
        HStack(spacing: LwyTokens.Space.step2) {
            Text(verbatim: feature.title(locale: locale))
            if let badge = feature.badge {
                Text(verbatim: badge)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .accessibilityIdentifier("workspace.feature.\(feature.id).badge")
            }
        }
    }

    /// Column 3: the selected feature's page, with the connection notice above it.
    private var pageColumn: some View {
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
        .toolbar { workspaceActions }
    }

    @ToolbarContentBuilder private var workspaceActions: some ToolbarContent {
        ToolbarItemGroup(placement: .primaryAction) {
            Button { showAppearance = true } label: { AppIcon.palette.image }
                .accessibilityLabel(Text(L.key(.settingsPersonalize)))
                .help(Text(L.key(.settingsPersonalize)))
            // With the form in Settings the connection is configured once there; the toolbar
            // keeps no entry for it, and the notice below the heading leads there when needed.
            if connectionPlacement == .sheet {
                Button { showConnection = true } label: {
                    (session.connected ? AppIcon.network : AppIcon.networkOffline).image
                }
                .accessibilityLabel(Text(L.key(.workspaceConnection)))
                .help(Text(L.key(.workspaceConnection)))
            }
        }
    }

    private var featureHeading: some View {
        HStack(spacing: LwyTokens.Space.step3) {
            if let feature = selected {
                feature.icon.image.foregroundStyle(palette.accent(colorScheme: colorScheme))
                Text(verbatim: feature.title(locale: locale)).font(.title3.weight(.semibold))
                Spacer()
                if feature.group == .tools {
                    Text(L.key(.workspaceLocalOnly))
                        .font(.caption).foregroundStyle(.secondary)
                }
            }
        }
        .padding(LwyTokens.Space.step5)
    }

    @ViewBuilder private var selectedFeature: some View {
        if registry == nil {
            ContentUnavailableView {
                Label { Text(L.key(.workspaceInvalidRegistration)) } icon: { AppIcon.warning.image }
            } description: { Text(L.key(.workspaceInvalidRegistrationHint)) }
        } else if let feature = selected {
            // The split view's detail column is the page's navigation host. A NavigationStack
            // nested here built every page twice at launch, losing its first state; a page that
            // needs push navigation brings its own stack.
            Group {
                feature.content(session)
            }
            .id(feature.refreshesWithConnection ? "\(feature.id)-\(session.generation)" : feature.id)
        } else {
            ContentUnavailableView {
                Label { Text(L.key(.workspaceSelectFeature)) } icon: { AppIcon.grid.image }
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
}

/// Each navigation group's heading and icon.
extension ClientWorkspaceView {
    /// The fallback group `workspace` has no contract group; every other group's wording and icon
    /// come from its contract group.
    private func groupTitle(_ group: ClientFeatureGroup) -> LocalizedStringResource {
        L.key(group.navGroup.map(Self.titleKey) ?? .layoutWorkspace)
    }

    private func groupIcon(_ group: ClientFeatureGroup) -> AppIcon {
        group.navGroup.map(Self.icon) ?? .grid
    }

    /// `workspace.<group>` (`groupWording` in the tests holds every contract group to its own key).
    /// Two switches, since the complexity lint caps one below the group count; the keys stay
    /// literal so the i18n check sees each one used.
    static func titleKey(_ group: NavGroup) -> LwyKitStringKey {
        switch group {
        case .dashboard: .workspaceDashboard
        case .manage: .workspaceManage
        case .learn: .workspaceLearn
        case .work: .workspaceWork
        case .review: .workspaceReview
        case .runtime: .workspaceRuntime
        default: laterTitleKey(group)
        }
    }

    private static func laterTitleKey(_ group: NavGroup) -> LwyKitStringKey {
        switch group {
        case .tools: .workspaceTools
        case .design: .workspaceDesign
        case .productivity: .workspaceProductivity
        case .life: .workspaceLife
        case .device: .workspaceDevice
        case .research: .workspaceResearch
        case .featureWiki: .workspaceFeatureWiki
        default: .layoutWorkspace
        }
    }

    /// One icon per contract group (`groupWording` in the tests); a table rather than a switch,
    /// which the complexity lint caps below the group count.
    static let icons: [NavGroup: AppIcon] = [
        .dashboard: .grid, .manage: .settings, .learn: .learn, .work: .document, .review: .check, .runtime: .events,
        .tools: .tools, .design: .palette, .productivity: .clock, .life: .sun, .device: .computer,
        .research: .search,
        .featureWiki: .wiki,
    ]

    private static func icon(_ group: NavGroup) -> AppIcon {
        icons[group] ?? .grid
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
