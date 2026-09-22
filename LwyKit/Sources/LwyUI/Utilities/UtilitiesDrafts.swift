import Foundation
import LwyCore
import Observation

/// The shell owns this session-only workspace, so appearance and navigation cannot erase pasted drafts.
@MainActor @Observable
public final class UtilitiesDrafts {
    public var colorSource = "#6750A4"
    public var dateSource = ""
    public var dateMode = UtilityDateInput.iso
    var json = UtilityJSONDraft()
    var base64 = UtilityStringDraft()
    var url = UtilityURLDraft()
    var hash = UtilityStringDraft()
    var uuid = UtilityStringDraft()
    var text = UtilityStringDraft()
    var hashAlgorithm = UtilityHashAlgorithm.sha256
    var uuidCount = 1
    public init() {}
}

@MainActor @Observable
final class UtilityStringDraft {
    var source = "" { didSet { if !oldValue.utf8.elementsEqual(source.utf8) { job.clear(); revision += 1 } } }
    private(set) var revision = 0
    let job = UtilityTask<String>()
    func clear() { source = ""; job.clear() }
}

@MainActor @Observable
final class UtilityJSONDraft {
    var source = "" { didSet { if !oldValue.utf8.elementsEqual(source.utf8) { job.clear(); revision += 1 } } }
    var deep = true { didSet { if oldValue != deep { refresh() } } }
    var autoFix = true { didSet { if oldValue != autoFix { refresh() } } }
    private(set) var revision = 0
    let job = UtilityTask<UtilityJSON>()

    func inspect() {
        let source = source, deep = deep, autoFix = autoFix
        job.run { try UtilityJSON.parse(source, deep: deep, autoFix: autoFix) }
    }

    func clear() { source = ""; job.clear() }
    private func refresh() {
        if job.result != nil || job.isWorking { inspect() }
        else { job.clear() }
    }
}
