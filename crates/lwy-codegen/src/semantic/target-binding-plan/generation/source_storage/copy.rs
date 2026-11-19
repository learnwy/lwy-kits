//! Exact copies of the source-facing closed models, alongside their Wire owner.
use super::*;
use private::Copy;
macro_rules! scalar { ($($t:ty),*) => { $(impl Copy for $t { fn fields(&self,s:&BindingSourceStorageV1,_:u32)->Result<BindingSourceOwnedV1<Self>,Error> { Ok(s.own(*self)) } })* }; }
scalar!(
    u32,
    u64,
    i32,
    bool,
    DeclarationKind,
    OriginId,
    OriginTransform,
    MappingRole,
    Ownership,
    ReturnOwnership,
    DeclCallMode,
    CodecProfile,
    BindingArgumentKindV1,
    TargetVisibilityV1,
    DeclarationFiniteKindV1
);
impl Copy for String {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        _: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        let mut out = String::new();
        out.try_reserve_exact(self.len())
            .map_err(|_| Error::Limit)?;
        out.push_str(self);
        Ok(s.own(out))
    }
}
impl<T: Copy + Wire> Copy for Vec<T> {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        let mut out = s.own(Vec::new());
        out.try_reserve_exact(self.len())
            .map_err(|_| Error::Limit)?;
        for value in self {
            out.push(s.copy_at(value, d)?.into_inner());
        }
        Ok(out)
    }
}
impl<T: Copy + Wire> Copy for Option<T> {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        Ok(s.own(match self {
            Some(v) => Some(s.copy_at(v, d)?.into_inner()),
            None => None,
        }))
    }
}
impl Copy for Box<DeclSignature> {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        boxed(s, s.copy_at(self.as_ref(), d)?)
    }
}
pub(in crate::semantic::target_binding_plan) fn boxed(
    s: &BindingSourceStorageV1,
    value: BindingSourceOwnedV1<DeclSignature>,
) -> Result<BindingSourceOwnedV1<Box<DeclSignature>>, Error> {
    let layout = std::alloc::Layout::new::<DeclSignature>();
    // SAFETY: DeclSignature is non-zero-sized. The global allocator returns
    // layout-aligned storage or null. The value stays guarded until success;
    // Box receives this initialized allocation with the identical allocator.
    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<DeclSignature>();
    if pointer.is_null() {
        return Err(Error::Limit);
    }
    unsafe {
        pointer.write(value.into_inner());
        Ok(s.own(Box::from_raw(pointer)))
    }
}
macro_rules! record { ($t:ty;$($f:ident),*)=>{ impl Copy for $t { fn fields(&self,s:&BindingSourceStorageV1,d:u32)->Result<BindingSourceOwnedV1<Self>,Error> { $(let $f=s.copy_at(&self.$f,d)?;)* Ok(s.own(Self { $($f:$f.into_inner()),* })) } } }; }
macro_rules! newtype {
    ($t:ty) => {
        impl Copy for $t {
            fn fields(
                &self,
                s: &BindingSourceStorageV1,
                d: u32,
            ) -> Result<BindingSourceOwnedV1<Self>, Error> {
                Ok(s.own(Self(s.copy_at(&self.0, d)?.into_inner())))
            }
        }
    };
}
newtype!(Digest);
record!(Revision;component,major,minor,patch,content);
record!(SemVersion;major,minor,patch,prerelease,build);
record!(PackageInstanceId;name,version,source);
record!(ModuleId;package,path);
record!(RenderSymbolId;module,declaration_path,kind,occurrence);
record!(FileId;package,path);
record!(SourceRevision;content,host_sequence,editor_version);
record!(ByteRange;start,end);
record!(SourceOrigin;file,revision,range);
record!(OriginEntry;id,source,parents,transform,symbol,instance,helper);
record!(GeneratedMapping;artifact,artifact_content,generated,origins,role);
record!(OriginTable;schema,major,minor,snapshot,entries,mappings);
record!(HelperRequirement;contract_id,revision,symbols);
record!(BoundDecl;trait_symbol,arguments);
record!(TypeParameterDecl;name,bounds);
record!(ConstParameterDecl;name);
record!(ParameterDecl;name,ty,ownership);
record!(OperationRef;interface_id,version,operation);
record!(DeclSignature;type_parameters,const_parameters,codec_profile_parameters,parameters,returns,return_ownership,call_mode,effects);
record!(BindingSourceDefinitionV1;declaration,declaration_origin,body_origin);
record!(BindingSourceMemberV1;owner,member);
record!(BindingCheckedCallEdgeV1;caller,callee,call_origin,callee_arguments,callee_signature,member);
impl Copy for BuiltinSourceRef {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        Ok(s.own(match self {
            Self::Symbol(v) => Self::Symbol(s.copy_at(v, d)?.into_inner()),
            Self::Syntax { production } => Self::Syntax {
                production: s.copy_at(production, d)?.into_inner(),
            },
            Self::Boundary { schema, field } => {
                let schema = s.copy_at(schema, d)?;
                let field = s.copy_at(field, d)?;
                Self::Boundary {
                    schema: schema.into_inner(),
                    field: field.into_inner(),
                }
            }
        }))
    }
}
impl Copy for DeclType {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        Ok(s.own(match self {
            Self::Parameter(v) => Self::Parameter(*v),
            Self::SelfType => Self::SelfType,
            Self::Tuple(v) => Self::Tuple(s.copy_at(v, d)?.into_inner()),
            Self::Callable(v) => Self::Callable(s.copy_at(v, d)?.into_inner()),
            Self::Named { symbol, args } => {
                let symbol = s.copy_at(symbol, d)?;
                let args = s.copy_at(args, d)?;
                Self::Named {
                    symbol: symbol.into_inner(),
                    args: args.into_inner(),
                }
            }
        }))
    }
}
impl Copy for DeclArgument {
    fn fields(
        &self,
        s: &BindingSourceStorageV1,
        d: u32,
    ) -> Result<BindingSourceOwnedV1<Self>, Error> {
        Ok(s.own(match self {
            Self::Type(v) => Self::Type(s.copy_at(v, d)?.into_inner()),
            Self::Length(v) => Self::Length(*v),
            Self::LengthParameter(v) => Self::LengthParameter(*v),
            Self::CodecProfile(v) => Self::CodecProfile(*v),
            Self::CodecProfileParameter(v) => Self::CodecProfileParameter(*v),
        }))
    }
}
