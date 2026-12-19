//! Exact closed schemas for committed public DESIGN DTOs.
use super::super::super::*;
use super::super::wire::*;
use super::{wire_read::Reader, wire_stack::Stack, wire_write::Writer};
use crate::semantic::{codec_plan::*, graph::*, request::*, symbol::*};
use TargetResourceReadErrorV1 as E;
wire_newtype!(TypeId, u32);
wire_newtype!(OriginId, u64);
wire_newtype!(SchemaId, u32);
wire_newtype!(DefinitionIdV1, u32);
impl Wire for Digest {
    fn write<'a>(&'a self, writer: &mut Writer<'a, '_, '_>) -> Result<(), E> {
        if self.0.len() != 64 {
            return Err(E::Encoding);
        }
        for byte in self.0.bytes() {
            writer.unit()?;
            if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
                return Err(E::Encoding);
            }
        }
        writer.text(&self.0)
    }
    fn read(reader: &mut Reader<'_, '_>, node: usize, slot: usize) -> Result<(), E> {
        let text = reader.text(node)?;
        if text.len() != 64 {
            return Err(E::Encoding);
        }
        for byte in text.bytes() {
            reader.work.unit().map_err(|_| E::Limit)?;
            if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
                return Err(E::Encoding);
            }
        }
        reader.store(slot, Self(text))
    }
}
wire_record!(Revision; component:String, major:u32, minor:u32, patch:u32, content:Digest);
wire_record!(SemVersion; major:u32, minor:u32, patch:u32, prerelease:Option<String>, build:Option<String>);
wire_record!(PackageInstanceId; name:String, version:SemVersion, source:Digest);
wire_record!(ModuleId; package:PackageInstanceId, path:Vec<String>);
wire_record!(RenderSymbolId; module:ModuleId, declaration_path:Vec<String>, kind:DeclarationKind, occurrence:Option<u64>);
wire_units!(DeclarationKind; Record,Enum,Union,Newtype,Alias,Function,Constant,Trait,Method,ResourceKind,Capability,Library,Operation,Codec,Slot,BuiltinType,Field,Case,Parameter,Local,TypeParameter,ConstParameter,ImportAlias);
wire_units!(Visibility; Private,Public);
wire_units!(ScalarKind; Bool,Unit,Never,Int8,Int16,Int32,Int64,UInt8,UInt16,UInt32,UInt64,Float32,Float64,BigInt,Decimal,Scalar,String,Bytes,Regex,Duration,Json);
wire_units!(CallMode; Sync,Async);
wire_units!(Ownership; Value,Own,Borrow);
wire_units!(ReturnOwnership; Value,Owned);
wire_units!(RuntimeTokenKind; Scope,Grant,Borrow);
wire_units!(OpaqueRole; Effect,Transition,Slot,View,EventBinding);
wire_units!(CodecProfile; LegacyDeclV1,CheckedLegacyV1,PortableJsonV1);
wire_enum!(NominalArgumentV1; Type,Length,Codec(value:CodecProfile));
wire_record!(ConcreteTypeIdentity; declaration:RenderSymbolId, type_arguments:Vec<TypeId>, const_arguments:Vec<u64>, argument_order:Vec<NominalArgumentV1>);
wire_record!(RenderedField; name:String, wire_name:String, ty:TypeId, optional:bool, visibility:Visibility, origin:OriginId);
wire_record!(EnumCase; name:String, wire_name:String, constructor_visibility:Visibility);
wire_record!(UnionCase; name:String, tag:String, fields:Vec<RenderedField>, constructor_visibility:Visibility);
wire_record!(Parameter; ty:TypeId, ownership:Ownership);
wire_record!(Callable; mode:CallMode, parameters:Vec<Parameter>, returns:TypeId, return_ownership:ReturnOwnership, effects:Vec<OperationRef>);
wire_record!(Derive; protocol:String, codec_profile:Option<CodecProfile>);
wire_record!(TypeNode; id:TypeId, origin:OriginId, shape:TypeShape, derives:Vec<Derive>);
wire_record!(TypeAlias; symbol:RenderSymbolId, target:TypeId, visibility:Visibility, origin:OriginId);
wire_record!(SemanticTypeGraph; schema:String, major:u32, minor:u32, semantics:Revision, nodes:Vec<TypeNode>, roots:Vec<TypeId>, aliases:Vec<TypeAlias>);
wire_units!(KotlinRoute; Jvm,Android,Native);
wire_enum!(Dialect; TypeScript,Swift,Kotlin{route:KotlinRoute,jvm_target:Option<u32>},Rust,Cpp,C);
wire_record!(RenderLimits; type_nodes:u64, artifact_files:u32, artifact_bytes:u64, steps:u64);
wire_record!(ModuleName; module:ModuleId, target:Vec<String>);
wire_record!(RenderExport; function:RenderSymbolId, callable:TypeId, type_arguments:Vec<TypeId>, const_arguments:Vec<u64>, name:String, abi:RenderAbiContract);
wire_record!(TypeEmissionRequest; graph:SemanticTypeGraph, dialect:Dialect, module_names:Vec<ModuleName>, native_exports:Vec<RenderExport>, codecs:Vec<CodecRequest>, helper_contracts:Vec<HelperContract>, origins:OriginTable, limits:RenderLimits);
wire_units!(CallingConvention; C,TargetNative);
wire_units!(Endianness; Little,Big);
wire_units!(AbiLayout; OpaqueV1,ExactBuildInternal);
wire_units!(PanicExceptionMode; NoForeignUnwind);
wire_record!(RenderAbiContract; id:String,major:u32,minor:u32,calling_convention:CallingConvention,target_triple:String,pointer_bits:u32,byte_bits:u32,endianness:Endianness,layout:AbiLayout,allocator_id:Option<String>,panic_exception_mode:PanicExceptionMode,thread_contract:Revision);
wire_units!(DeclCallMode; Sync,Async,SuspendingIntrinsic);
wire_enum!(DeclType; Parameter(index:u32),SelfType,Named{symbol:RenderSymbolId,args:Vec<DeclArgument>},Tuple(values:Vec<DeclType>),Callable(signature:Box<DeclSignature>); recursive declaration);
wire_enum!(DeclArgument; Type(value:DeclType),Length(value:u64),LengthParameter(value:u32),CodecProfile(value:CodecProfile),CodecProfileParameter(value:u32));
wire_record!(BoundDecl; trait_symbol:RenderSymbolId,arguments:Vec<DeclType>);
wire_record!(TypeParameterDecl; name:String,bounds:Vec<BoundDecl>);
wire_record!(ConstParameterDecl; name:String);
wire_record!(ParameterDecl; name:String,ty:DeclType,ownership:Ownership);
wire_record!(DeclSignature; type_parameters:Vec<TypeParameterDecl>,const_parameters:Vec<ConstParameterDecl>,codec_profile_parameters:Vec<String>,parameters:Vec<ParameterDecl>,returns:DeclType,return_ownership:ReturnOwnership,call_mode:DeclCallMode,effects:Vec<OperationRef>);
wire_record!(OperationRef; interface_id:String,version:u32,operation:String);
wire_record!(HelperRequirement; contract_id:String,revision:Revision,symbols:Vec<String>);
wire_record!(HelperSymbol; id:String,signature:DeclSignature,abi:Option<RenderAbiContract>);
wire_record!(HelperContract; id:String,revision:Revision,public_entry:String,symbols:Vec<HelperSymbol>,algorithm_revision:Revision,data_revisions:Vec<Revision>,catalogue_leaves:Vec<String>,transitive:Vec<HelperRequirement>);
wire_record!(NewtypeConversion; ty:TypeId,to_wire:RenderSymbolId,from_wire:RenderSymbolId);
wire_units!(OriginTransform; Source,Specialization,Closure,AsyncFrame,Sequencing,Codec,Helper,Adapter,Synthetic);
wire_units!(MappingRole; UserExpression,Declaration,GeneratedGlue,HelperCall);
wire_record!(ByteRange; start:u64,end:u64);
wire_record!(FileId; package:PackageInstanceId,path:String);
wire_record!(SourceRevision; content:Digest,host_sequence:u64,editor_version:Option<i32>);
wire_record!(SourceOrigin; file:FileId,revision:SourceRevision,range:ByteRange);
wire_record!(OriginEntry; id:OriginId,source:Option<SourceOrigin>,parents:Vec<OriginId>,transform:OriginTransform,symbol:Option<RenderSymbolId>,instance:Option<String>,helper:Option<Revision>);
wire_record!(GeneratedMapping; artifact:String,artifact_content:Digest,generated:ByteRange,origins:Vec<OriginId>,role:MappingRole);
wire_record!(OriginTable; schema:String,major:u32,minor:u32,snapshot:Digest,entries:Vec<OriginEntry>,mappings:Vec<GeneratedMapping>);
wire_record!(CodecIdentity; edition:String,package:String,module:String,root_type:String,profile:CodecProfile,schema_version:u32);
wire_record!(CodecRequest; root:TypeId,identity:CodecIdentity,newtype_conversions:Vec<NewtypeConversion>);
wire_units!(FieldPresence; Required,Optional);
wire_units!(MapRepresentation; StringObject,EntryArray);
wire_record!(SchemaField; wire_name:String,child:SchemaId,presence:FieldPresence);
wire_record!(SchemaCase; tag:String,payload:Vec<SchemaField>);
wire_enum!(SchemaNode; Scalar(kind:ScalarKind),Never,Tuple(values:Vec<SchemaId>),Array{element:SchemaId,length:Option<u64>},Map{key:SchemaId,value:SchemaId,representation:MapRepresentation},Set(value:SchemaId),Record{name:String,fields:Vec<SchemaField>},Enum{name:String,wire_values:Vec<String>},Union{name:String,tag:String,cases:Vec<SchemaCase>},Option(value:SchemaId),Nullable(value:SchemaId),Presence(value:SchemaId),Result{ok:SchemaId,error:SchemaId},Outcome{success:SchemaId,error:SchemaId},Newtype{name:String,underlying:SchemaId});
wire_units!(SymbolRole; Type,Constructor,Accessor,Clone,Release,CodecEncode,CodecDecode,CodecSchema,CodecIdentity);
wire_record!(SymbolKey; ty:TypeId,role:SymbolRole,member:Option<String>);
wire_record!(EmittedSymbol; module:Vec<String>,name:String,artifact:String);
wire_record!(TypeSymbol; key:SymbolKey,target:EmittedSymbol);
wire_record!(AliasSymbol; symbol:RenderSymbolId,target:TypeId,emitted:EmittedSymbol);
wire_units!(ArtifactKind; TargetSource,Header,Manifest,OriginMap,Documentation,Resource,Notice);
