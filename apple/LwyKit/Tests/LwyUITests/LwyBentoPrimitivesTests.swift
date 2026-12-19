import LwyDesign
import LwyUI
import Testing

@Suite("Bento primitives map status tones and device states to semantic token roles")
struct LwyBentoPrimitivesTests {
    @Test("Status tones bind matching foreground and soft background token roles")
    func toneRoles() {
        #expect(LwyStatusTone.ok.roles.ink == .ok)
        #expect(LwyStatusTone.ok.roles.fill == .okSoft)
        #expect(LwyStatusTone.warn.roles.ink == .warn)
        #expect(LwyStatusTone.crit.roles.fill == .critSoft)
        #expect(LwyStatusTone.info.roles.ink == .info)
    }

    @Test("Device state strings map to deterministic status tones")
    func deviceStates() {
        #expect(LwyStatusTone.deviceState("running") == .ok)
        #expect(LwyStatusTone.deviceState("online") == .ok)
        #expect(LwyStatusTone.deviceState("revoked") == .crit)
        #expect(LwyStatusTone.deviceState("capability_degraded") == .warn)
        #expect(LwyStatusTone.deviceState("offline") == .info)
    }
}
