//! Closed DTO codecs. Macros expand source schemas; no runtime schema discovery.
use super::super::TargetResourceReadErrorV1 as E;
use super::codec::{wire_read::Reader, wire_stack::Stack, wire_write::Writer};
use crate::semantic::{request::*, target_types::TargetTypeRefV1};
use std::any::Any;
pub(in crate::semantic) trait Inspect {
    fn as_any(&self) -> &dyn Any;
}
impl<T: Any> Inspect for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}
pub(in crate::semantic) trait Wire: Any + Inspect {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E>;
    /// Default retains every custom semantic writer check. Closed records only
    /// override queue layout; payload Value visits remain independent.
    fn write_sequence<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        self.write(writer)
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E>
    where
        Self: Sized;
    fn discard(self, _: &mut Cleanup)
    where
        Self: Sized,
    {
        drop(self);
    }
}
/// Disposal reserves are acquired during ordinary reading, never on failure.
pub(in crate::semantic) struct Cleanup {
    pub(in crate::semantic::target_resource) declarations: Vec<DeclType>,
    pub(in crate::semantic::target_resource) references: Vec<TargetTypeRefV1>,
    running: bool,
}
impl Cleanup {
    pub(in crate::semantic) fn empty() -> Self {
        Self {
            declarations: Vec::new(),
            references: Vec::new(),
            running: false,
        }
    }
    pub(in crate::semantic) fn new(capacity: usize) -> Result<Self, E> {
        let mut declarations = Vec::new();
        let mut references = Vec::new();
        declarations
            .try_reserve_exact(capacity)
            .map_err(|_| E::Limit)?;
        references
            .try_reserve_exact(capacity)
            .map_err(|_| E::Limit)?;
        Ok(Self {
            declarations,
            references,
            running: false,
        })
    }
    pub(in crate::semantic::target_resource) fn declaration(&mut self, value: DeclType) {
        self.declarations.push(value);
        self.run();
    }
    pub(in crate::semantic::target_resource) fn reference(&mut self, value: TargetTypeRefV1) {
        self.references.push(value);
        self.run();
    }
    fn run(&mut self) {
        if self.running {
            return;
        }
        self.running = true;
        loop {
            if let Some(value) = self.declarations.pop() {
                match value {
                    DeclType::Parameter(_) | DeclType::SelfType => {}
                    DeclType::Named { symbol, args } => {
                        drop(symbol);
                        args.discard(self);
                    }
                    DeclType::Tuple(values) => values.discard(self),
                    DeclType::Callable(signature) => (*signature).discard(self),
                }
            } else if let Some(value) = self.references.pop() {
                match value {
                    TargetTypeRefV1::Graph(_) => {}
                    TargetTypeRefV1::Library {
                        declaration,
                        arguments,
                    } => {
                        drop(declaration);
                        arguments.discard(self);
                    }
                }
            } else {
                break;
            }
        }
        self.running = false;
    }
}
impl Wire for String {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.text(self)
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let value = reader.text(node)?;
        reader.store(slot, value)
    }
}
impl Wire for bool {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.raw(if *self { b"true" } else { b"false" })
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let value = reader.boolean(node)?;
        reader.store(slot, value)
    }
}
macro_rules! unsigned {
    ($ty:ty) => {
        impl Wire for $ty {
            fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
                writer.unsigned(u64::from(*self))
            }
            fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
                let value = reader.unsigned(node, <$ty>::MAX.into())?;
                reader.store(slot, value as $ty)
            }
        }
    };
}
unsigned!(u32);
unsigned!(u64);
// Only SourceRevision.editor_version uses this signed type in the closed schema.
// The field's version-one rule is null or a canonical full-domain signed decimal string.
impl Wire for i32 {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.editor(*self)
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let value = reader.editor(node)?;
        reader.store(slot, value)
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.raw(b"[")?;
        for (index, value) in self.iter().enumerate() {
            if index != 0 {
                writer.raw(b",")?;
            }
            writer.value(value)?;
        }
        writer.raw(b"]")
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let children = reader.children(node, false)?;
        let mut pending = Stack::new();
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(children.len())
            .map_err(|_| E::Limit)?;
        for child in children {
            slots.push(reader.schedule::<T>(child, &mut pending)?);
        }
        reader.group(&mut pending, move |reader| {
            let mut values = Vec::new();
            values
                .try_reserve_exact(slots.len())
                .map_err(|_| E::Limit)?;
            for child in slots {
                if reader.work.unit().is_err() {
                    values.discard(&mut reader.cleanup);
                    return Err(E::Limit);
                }
                values.push(reader.take::<T>(child)?);
            }
            reader.store(slot, values)
        })
    }
    fn discard(self, cleanup: &mut Cleanup) {
        for value in self {
            value.discard(cleanup);
        }
    }
}
impl<T: Wire> Wire for Option<T> {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        match self {
            Some(value) => writer.value(value),
            None => writer.raw(b"null"),
        }
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        if reader.is_null(node) {
            return reader.store::<Self>(slot, None);
        }
        let mut pending = Stack::new();
        let child = reader.schedule::<T>(node, &mut pending)?;
        reader.group(&mut pending, move |reader| {
            let value = reader.take::<T>(child)?;
            reader.store(slot, Some(value))
        })
    }
    fn discard(self, cleanup: &mut Cleanup) {
        if let Some(value) = self {
            value.discard(cleanup);
        }
    }
}
impl<T: Wire> Wire for Box<T> {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        writer.value(self.as_ref())
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let mut pending = Stack::new();
        let child = reader.schedule::<T>(node, &mut pending)?;
        reader.group(&mut pending, move |reader| {
            let value = reader.take::<T>(child)?;
            reader.store(slot, Box::new(value))
        })
    }
    fn discard(self, cleanup: &mut Cleanup) {
        (*self).discard(cleanup);
    }
}
macro_rules! wire_record {
    ($ty:ty; $($field:ident: $ft:ty),* $(,)?) => { impl Wire for $ty {
        fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
            writer.record_static(&[$((stringify!($field), const { Writer::field_bytes(stringify!($field)) }, &self.$field as &dyn Wire)),*])
        }
        fn write_sequence<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
            writer.record_sequence(&[$((stringify!($field), const { Writer::field_bytes(stringify!($field)) }, &self.$field as &dyn Wire)),*])
        }
        fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
            let fields = reader.record(node, &[$(stringify!($field)),*])?;
            let mut fields = fields.into_iter(); let mut pending = Stack::new();
            $(let $field = reader.schedule::<$ft>(fields.next().ok_or(E::Encoding)?, &mut pending)?;)*
            reader.group(&mut pending, move |reader| {
                $(let $field = reader.take::<$ft>($field)?;)*
                reader.store(slot, Self { $($field),* })
            })
        }
        fn discard(self, cleanup: &mut Cleanup) { $(self.$field.discard(cleanup);)* }
    } };
}
macro_rules! wire_newtype {
    ($ty:ty, $inner:ty) => {
        impl Wire for $ty {
            fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
                self.0.write(writer)
            }
            fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
                let mut pending = Stack::new();
                let child = reader.schedule::<$inner>(node, &mut pending)?;
                reader.group(&mut pending, move |reader| {
                    let value = reader.take::<$inner>(child)?;
                    reader.store(slot, Self(value))
                })
            }
        }
    };
}
macro_rules! wire_units {
    ($ty:ty; $($variant:ident $(=> $tag:literal)?),* $(,)?) => { impl Wire for $ty {
        fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> { match self { $(Self::$variant => writer.variant(wire_units!(@tag $variant $(,$tag)?), &[]),)* } }
        fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
            let (tag, values) = reader.variant(node)?;
            if !values.is_empty() { return Err(E::Encoding); }
            let value = match tag.as_str() { $(wire_units!(@tag $variant $(,$tag)?) => Self::$variant,)* _ => return Err(E::Encoding) };
            reader.store(slot, value)
        }
    } };
    (@tag $variant:ident,$tag:literal)=>{$tag};
    (@tag $variant:ident)=>{stringify!($variant)};
}
pub(in crate::semantic) use {wire_newtype, wire_record, wire_units};
macro_rules! wire_enum {
    ($ty:ty; $($variant:ident $(=> $tag:literal)? $(($tuple:ident: $tt:ty))? $({$($field:ident: $ft:ty),* $(,)?})?),* $(,)? $(; recursive $method:ident)?) => { impl Wire for $ty {
        fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
            match self { $(Self::$variant $(($tuple))? $({$($field),*})? =>
                writer.variant(wire_units!(@tag $variant $(,$tag)?), &[$($tuple as &dyn Wire,)? $($($field as &dyn Wire,)*)?]),)* }
        }
        fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
            let (tag, values) = reader.variant(node)?;
            match tag.as_str() { $(wire_units!(@tag $variant $(,$tag)?) => {
                let mut values = values.into_iter(); let mut pending = Stack::new();
                $(let $tuple = reader.schedule::<$tt>(values.next().ok_or(E::Encoding)?, &mut pending)?;)?
                $($(let $field = reader.schedule::<$ft>(values.next().ok_or(E::Encoding)?, &mut pending)?;)*)?
                if values.next().is_some() { return Err(E::Encoding); }
                reader.group(&mut pending, move |reader| {
                    $(let $tuple = reader.take::<$tt>($tuple)?;)?
                    $($(let $field = reader.take::<$ft>($field)?;)*)?
                    reader.store(slot, Self::$variant $(($tuple))? $({$($field),*})?)
                })
            },)* _ => Err(E::Encoding) }
        }
        fn discard(self, cleanup: &mut Cleanup) {
            wire_enum!(@dispose self, cleanup; $($method)?; $($variant $(($tuple))? $({$($field),*})?),*);
        }
    } };
    (@dispose $value:ident, $cleanup:ident; $method:ident; $($rest:tt)*) => { $cleanup.$method($value); };
    (@dispose $value:ident, $cleanup:ident; ; $($variant:ident $(($tuple:ident))? $({$($field:ident),*})?),*) => {
        match $value { $(Self::$variant $(($tuple))? $({$($field),*})? => {
            $($tuple.discard($cleanup);)? $($($field.discard($cleanup);)*)?
        },)* }
    };
}
pub(in crate::semantic) use wire_enum;
