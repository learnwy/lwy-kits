// Rejected fixture: SwiftLint must report the force cast in strict mode.
func length(of value: Any) -> Int {
    (value as! String).count
}
