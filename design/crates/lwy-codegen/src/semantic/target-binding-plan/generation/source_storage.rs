//! Reserved storage for source-owned neutral metadata; never a source capability.
use super::super::*;
use crate::semantic::{
    graph::*,
    request::*,
    target_resource::{self, wire::closed_wire::*},
    target_types::*,
};
use std::{cell::RefCell, rc::Rc};
type Error = target_resource::TargetResourceReadErrorV1;
mod copy;
mod private {
    use super::*;
    pub trait Value: std::any::Any + Sized {
        fn adopt(self, storage: &BindingSourceStorageV1) -> BindingSourceOwnedV1<Self>;
    }
    impl<T: Wire> Value for T {
        fn adopt(self, storage: &BindingSourceStorageV1) -> BindingSourceOwnedV1<Self> {
            BindingSourceOwnedV1 {
                value: Some(self),
                cleanup: storage.cleanup.clone(),
                dispose: |value, cleanup| value.discard(cleanup),
            }
        }
    }
    pub trait Copy: BindingSourceValueV1 + Sized {
        fn fields(
            &self,
            storage: &BindingSourceStorageV1,
            depth: u32,
        ) -> Result<BindingSourceOwnedV1<Self>, Error>;
    }
}
/// Closed metadata accepted by the schema owner's iterative disposal machinery.
pub trait BindingSourceValueV1: private::Value {}
impl<T: Wire> BindingSourceValueV1 for T {}
/// Closed subset with fallible variable-size copying in the schema owner.
pub trait BindingSourceCopyV1: BindingSourceValueV1 + private::Copy {}
impl<T: private::Copy> BindingSourceCopyV1 for T {}
/// A shared, pre-reserved disposal frontier for one original source preparation.
/// The caller must admit the recursive-node bound in its original work before
/// constructing metadata, and charge each copy before entering this storage.
#[derive(Clone)]
pub struct BindingSourceStorageV1 {
    cleanup: Rc<RefCell<Cleanup>>,
    depth: u32,
}
impl std::fmt::Debug for BindingSourceStorageV1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BindingSourceStorageV1")
            .finish_non_exhaustive()
    }
}
impl BindingSourceStorageV1 {
    /// Reserve both closed-schema disposal frontiers before adopting any value.
    /// Small control-object allocation follows the existing process-failure policy.
    pub fn new(nodes: usize, depth: u32) -> Result<Self, Error> {
        Ok(Self {
            cleanup: Rc::new(RefCell::new(Cleanup::new(nodes)?)),
            depth,
        })
    }
    /// Adopt metadata already bounded and admitted by the original source owner.
    /// This is ownership only; it performs no admission or authority conversion.
    pub fn own<T: BindingSourceValueV1>(&self, value: T) -> BindingSourceOwnedV1<T> {
        value.adopt(self)
    }
    /// Move a complete guarded signature into a fallibly allocated box.
    pub fn box_signature(
        &self,
        value: BindingSourceOwnedV1<DeclSignature>,
    ) -> Result<BindingSourceOwnedV1<Box<DeclSignature>>, Error> {
        copy::boxed(self, value)
    }
    /// Copy a preflighted bounded value. Every partial field remains owned until
    /// its complete parent is formed; errors use the reserved iterative frontier.
    pub fn copy<T: BindingSourceCopyV1>(
        &self,
        value: &T,
    ) -> Result<BindingSourceOwnedV1<T>, Error> {
        self.copy_at(value, self.depth)
    }
    fn copy_at<T: private::Copy>(
        &self,
        value: &T,
        depth: u32,
    ) -> Result<BindingSourceOwnedV1<T>, Error> {
        let depth = if std::any::TypeId::of::<T>() == std::any::TypeId::of::<DeclType>() {
            depth.checked_sub(1).ok_or(Error::Limit)?
        } else {
            depth
        };
        value.fields(self, depth)
    }
}
/// Neutral metadata whose error/success disposal retains its original reserve.
pub struct BindingSourceOwnedV1<T> {
    value: Option<T>,
    cleanup: Rc<RefCell<Cleanup>>,
    dispose: fn(T, &mut Cleanup),
}
impl<T> BindingSourceOwnedV1<T> {
    /// Move into a complete parent retained by this same reserved owner.
    pub fn into_inner(mut self) -> T {
        self.value.take().expect("owned metadata")
    }
}
impl<T> std::ops::Deref for BindingSourceOwnedV1<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value.as_ref().expect("owned metadata")
    }
}
impl<T> std::ops::DerefMut for BindingSourceOwnedV1<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("owned metadata")
    }
}
impl<T: std::fmt::Debug> std::fmt::Debug for BindingSourceOwnedV1<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.value.as_ref().expect("owned metadata").fmt(f)
    }
}
impl<T> Drop for BindingSourceOwnedV1<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            (self.dispose)(value, &mut self.cleanup.borrow_mut());
        }
    }
}
#[cfg(test)]
mod tests;
