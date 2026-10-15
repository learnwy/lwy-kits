// Rejected fixture: app code must not write with print or NSLog (custom rule no_print_or_nslog).
func report(total: Int) -> Int {
    print("total \(total)")
    return total
}
