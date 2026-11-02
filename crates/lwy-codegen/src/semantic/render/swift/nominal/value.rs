//! A generated value retains its exact defining owner without a public root constructor.
use super::*;
pub(in crate::semantic::render::swift) fn name(
    id: Id,
    out: &mut Text,
    k: &mut Kernel<'_, '_>,
) -> Result<(), E> {
    token("LwyNominalValue", id, out, k)
}
pub(super) fn source(n: &Node<'_>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("public final class ", k)?;
    name(n.id, out, k)?;
    out.push(" {\n    fileprivate let owner: LwyNominalBindings\n    fileprivate let root: CoreNominalValue<", k)?;
    marker(n.id, out, k)?;
    out.push(
        ">\n    fileprivate init(_ owner: LwyNominalBindings, _ root: CoreNominalValue<",
        k,
    )?;
    marker(n.id, out, k)?;
    out.push(
        ">) { self.owner = owner; self.root = root }\n    public func clone() throws -> ",
        k,
    )?;
    name(n.id, out, k)?;
    out.push(" { try ", k)?;
    name(n.id, out, k)?;
    out.push("(owner, root.clone()) }\n    public func release() throws { try root.release() }\n    public func value() throws -> CoreItem<CoreNominalShape<", k)?;
    marker(n.id, out, k)?;
    out.push(">> { try root.value() }\n}\n", k)
}
pub(super) fn owner_methods(n: &Node<'_>, out: &mut Text, k: &mut Kernel<'_, '_>) -> Result<(), E> {
    out.push("    public func ", k)?;
    token("adopt", n.id, out, k)?;
    out.push("(_ item: CoreItem<CoreNominalShape<", k)?;
    marker(n.id, out, k)?;
    out.push(">>) throws -> ", k)?;
    name(n.id, out, k)?;
    out.push(" { try ", k)?;
    name(n.id, out, k)?;
    out.push("(self, ", k)?;
    token("d", n.id, out, k)?;
    out.push(".witness.adopt(item)) }\n    public func ", k)?;
    token("validate", n.id, out, k)?;
    out.push("(_ value: ", k)?;
    name(n.id, out, k)?;
    out.push(") throws { try ", k)?;
    token("d", n.id, out, k)?;
    out.push(".witness.validate(value.root) }\n", k)
}
