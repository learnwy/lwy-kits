//! The factory-owned wrapper cluster: private nominal record/enum/union
//! wrappers and their typed staged operations, together with the layout,
//! frame, owner, and protocol modules that build them. Grouped to keep the
//! `emission` folder within the source-file cap; members stay scoped to the
//! emission module exactly as before.

pub(super) mod nominal;
