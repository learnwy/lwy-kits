//! The navigation surfaces every client renders, grouped to keep the crate root within the
//! folder-size cap. Re-exported at the crate root so the public `lwy_wire::menu` / `lwy_wire::nav`
//! module paths are unchanged:
//! - [`menu`] — `Menu`, the assembled menu every client renders
//! - [`nav`]  — `NavGroup`, the shared navigation group vocabulary

pub mod menu;
pub mod nav;
