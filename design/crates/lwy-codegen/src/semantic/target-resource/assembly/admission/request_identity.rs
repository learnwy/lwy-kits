//! Compare the original owner request with the resource's canonical table ordering.
use super::super::super::{TargetResourceReadErrorV1 as E, kernel::Kernel};
use crate::semantic::request::TypeEmissionRequest;

pub(in crate::semantic::target_resource) fn equal(
    expected: &TypeEmissionRequest,
    actual: &TypeEmissionRequest,
    k: &mut Kernel<'_, '_>,
) -> Result<bool, E> {
    let TypeEmissionRequest {
        graph,
        dialect,
        module_names,
        native_exports,
        codecs,
        helper_contracts,
        origins,
        limits,
    } = expected;
    if !k.equal(&graph.schema, &actual.graph.schema)?
        || graph.major != actual.graph.major
        || graph.minor != actual.graph.minor
        || !k.equal(&graph.semantics, &actual.graph.semantics)?
        || !k.equal(&graph.roots, &actual.graph.roots)?
        || !k.equal(&graph.aliases, &actual.graph.aliases)?
        || !k.equal(dialect, &actual.dialect)?
        || !k.equal(native_exports, &actual.native_exports)?
        || !k.equal(codecs, &actual.codecs)?
        || !k.equal(origins, &actual.origins)?
        || !k.equal(limits, &actual.limits)?
        || graph.nodes.len() != actual.graph.nodes.len()
        || module_names.len() != actual.module_names.len()
        || helper_contracts.len() != actual.helper_contracts.len()
    {
        return Ok(false);
    }
    k.order(&graph.nodes, |node| &node.id)?;
    k.order(module_names, |module| &module.module)?;
    k.order(helper_contracts, |contract| &contract.id)?;
    for node in &graph.nodes {
        k.unit()?;
        let Some(decoded) = k.find(&actual.graph.nodes, &node.id, |n| &n.id)? else {
            return Ok(false);
        };
        if !k.equal(node, decoded)? {
            return Ok(false);
        }
    }
    for module in module_names {
        k.unit()?;
        let Some(decoded) = k.find(&actual.module_names, &module.module, |m| &m.module)? else {
            return Ok(false);
        };
        if !k.equal(module, decoded)? {
            return Ok(false);
        }
    }
    for contract in helper_contracts {
        k.unit()?;
        let Some(decoded) = k.find(&actual.helper_contracts, &contract.id, |c| &c.id)? else {
            return Ok(false);
        };
        if !k.equal(contract, decoded)? {
            return Ok(false);
        }
    }
    Ok(true)
}
