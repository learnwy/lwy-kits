//! Constant-size task insertion and iterative disposal, without vector growth copies.
pub(in crate::semantic) struct Stack<T>(Option<Box<Link<T>>>);
struct Link<T> {
    item: T,
    next: Option<Box<Link<T>>>,
}
impl<T> Stack<T> {
    pub(in crate::semantic) fn new() -> Self {
        Self(None)
    }
    pub(in crate::semantic) fn push(&mut self, item: T) {
        self.0 = Some(Box::new(Link {
            item,
            next: self.0.take(),
        }));
    }
    pub(in crate::semantic) fn pop(&mut self) -> Option<T> {
        let Link { item, next } = *self.0.take()?;
        self.0 = next;
        Some(item)
    }
    pub(in crate::semantic::target_resource) fn top_mut(&mut self) -> Option<&mut T> {
        self.0.as_mut().map(|link| &mut link.item)
    }
}
impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}
