// Synthetic H types consume the actual emitted package and normal APP public exports.
import { Work, Store, ok, integer } from '@learnwy/app-core/values';
import { Buffers, boolValueType, bufferValueType, fixedIntegerType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1, GeneratedHostLeafV1, LeafHelperBindingV1, LeafBodyDefinitionV1,OrdinaryReleaseBindingV1,ValueRepresentationV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes, generated } from 'synthetic';

const opened=Work.open({funded:100_000_000n,maxScopes:128,maxDepth:128,liveBytes:100_000_000n,liveItems:100_000n},{cancelled:()=>false,admit:()=>true,released:()=>undefined});
if(opened.kind!=='ok')throw new Error('Work did not open');
const work=opened.value;
const store=new Store(work,{nodes:10_000n,edges:10_000n,payloadBytes:1_000_000n,references:10_000n});
const buffers=new Buffers(work,{outputBytes:1_000_000n,references:10_000n});
const type=(id:string)=>({id:`H.${id}`,revision:'1'});
const boolean=type('bool'),order=type('order'),limitsType=type('limits'),text=type('text'),error=type('size-error'),resultType=type('debug-result'),depth=type('depth'),bytes=type('bytes');
if(store.register([
 boolValueType(boolean),bufferValueType(text,'String'),fixedIntegerType(depth,'UInt32'),fixedIntegerType(bytes,'UInt64'),
 {...order,shape:{kind:'sum',cases:[{name:'less',members:[]},{name:'equal',members:[]},{name:'greater',members:[]}]},derives:[]},
 {...limitsType,shape:{kind:'record',names:['max_depth','max_bytes'],members:[depth,bytes]},derives:[]},
 {...error,shape:{kind:'sum',cases:[{name:'limit',members:[]}]},derives:[]},
 {...resultType,shape:{kind:'sum',cases:[{name:'ok',members:[text]},{name:'err',members:[error]}]},derives:[]},
]).kind!=='ok')throw new Error('Types did not register');
const limits:GeneratedBindingLimitsV1={entries:10,frames:24,contexts:64,callbackTickets:2,cleanupItems:32,argumentOffers:32,bindingBytes:4_194_304n,completionAccess:{completion_reads:2,final_report_reads:2,views_per_read:2}};
const bound=bindGeneratedHostModuleV1({work,store,buffers},limits,(binder)=>{
 const owners=createLwyTypes(binder,{types:{LType_S0:boolean,LSupport_S0:order,LSupport_S1:limitsType,LSupport_S2:text,LSupport_S3:error,LSupport_S4:resultType,LSupport_S5:depth,LSupport_S6:bytes},optionalFields:{LSupport_S1:{}},optionalCases:{},tupleNames:{}});
 if(owners.kind==='err')return owners;
 const {representations:r,bindings:b}=owners.value;
 const entries=generated.createModule(binder,{owners:owners.value,definitions:()=>({
  compareBool:{key:'H.compare',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[{mode:'borrow',representation:r.LType_S0.argumentRepresentation},{mode:'borrow',representation:r.LType_S0.argumentRepresentation}],result:r.LSupport_S0},
  debugBool:{key:'H.debug',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[{mode:'borrow',representation:r.LType_S0.argumentRepresentation},{mode:'borrow',representation:r.LSupport_S1.argumentRepresentation}],result:r.LSupport_S4},
 }),helpers:()=>({})});
 if(entries.kind==='err')return entries;
 function host<A extends readonly unknown[],R>(key:string,helper:LeafHelperBindingV1<A,R>,definition:Pick<LeafBodyDefinitionV1<A,R>,'arguments'|'result'>){
  const d={key,origin:'H.host',profile:'H.host',contract:'H.host',helpers:[helper],...definition};
  const args=binder.arguments(d.arguments);if(args.kind==='err')return args;
  return binder.leaf(d,args.value,(scope)=>scope.use(helper));
 }
 const voidResult=binder.voidResult();if(voidResult.kind==='err')return voidResult;const voidRepresentation=voidResult.value;
 function release<T>(key:string,helper:OrdinaryReleaseBindingV1<T>,representation:ValueRepresentationV1<T>){
  const definition:LeafBodyDefinitionV1<readonly[T],void>={key,origin:'H.host',profile:'H.host',contract:'H.host',arguments:[{mode:'own',representation:representation.argumentRepresentation}],result:voidRepresentation,helpers:[helper]};
  const args=binder.arguments(definition.arguments);if(args.kind==='err')return args;
  return binder.release(definition,args.value,helper,scope=>scope.use(helper));
 }
 const releaseOrder=release('H.releaseOrder',b.LSupport_S0.release,r.LSupport_S0);if(releaseOrder.kind==='err')return releaseOrder;
 const releaseLimits=release('H.releaseLimits',b.LSupport_S1.release,r.LSupport_S1);if(releaseLimits.kind==='err')return releaseLimits;
 const releaseError=release('H.releaseError',b.LSupport_S3.release,r.LSupport_S3);if(releaseError.kind==='err')return releaseError;
 const releaseResult=release('H.releaseResult',b.LSupport_S4.release,r.LSupport_S4);if(releaseResult.kind==='err')return releaseResult;
 const makeLimits=host('H.makeLimits',b.LSupport_S1.make,{arguments:[{mode:'borrow',representation:r.LSupport_S5.argumentRepresentation},{mode:'borrow',representation:r.LSupport_S6.argumentRepresentation}],result:r.LSupport_S1});
 if(makeLimits.kind==='err')return makeLimits;
 const index=binder.caseIndex(b.LSupport_S0,b.LSupport_S5);if(index.kind==='err')return index;
 const orderIndex=host('H.orderIndex',index.value,{arguments:[{mode:'borrow',representation:r.LSupport_S0.argumentRepresentation}],result:r.LSupport_S5});if(orderIndex.kind==='err')return orderIndex;
 const nativeResult=binder.hostResult(r.LSupport_S2,r.LSupport_S3);if(nativeResult.kind==='err')return nativeResult;
 const project=host('H.projectDebug',b.LSupport_S4.project,{arguments:[{mode:'borrow',representation:r.LSupport_S4.argumentRepresentation}],result:nativeResult.value});if(project.kind==='err')return project;
 const adapter=binder.sourceDebug({limits:b.LSupport_S1,sizeError:b.LSupport_S3,text:r.LSupport_S2,result:b.LSupport_S4});if(adapter.kind==='err')return adapter;
 const readLimits=host('H.readLimits',adapter.value.limitsToNative,{arguments:[{mode:'borrow',representation:r.LSupport_S1.argumentRepresentation}],result:adapter.value.nativeLimits});if(readLimits.kind==='err')return readLimits;
 return ok({...entries.value,makeLimits:makeLimits.value,orderIndex:orderIndex.value,project:project.value,readLimits:readLimits.value,releaseOrder:releaseOrder.value,releaseLimits:releaseLimits.value,releaseError:releaseError.value,releaseResult:releaseResult.value});
});
if(bound.kind!=='completed'||bound.value.kind!=='ok')throw new Error('Native generated module did not bind');
const module=bound.value.value;
function call<A extends readonly unknown[],R>(entry:GeneratedHostLeafV1<A,R>,...args:A):R{
 const offered=entry.prepare(...args);if(offered.kind!=='ok'||offered.value.kind!=='completed')throw new Error('Arguments did not prepare');
 const result=module.call(entry,offered.value.value);if(result.kind!=='ok'||result.value.kind!=='completed')throw new Error(`Native generated call failed: ${JSON.stringify(result)}`);
 if(module.call(entry,offered.value.value).kind!=='err')throw new Error('Consumed offer accepted');return result.value.value;
}
for(const[left,right,expected]of [[false,true,0],[true,true,1],[true,false,2]]as const){
 const actual=call(module.entries.compareBool,left,right);
 if(BigInt(call(module.entries.orderIndex,actual))!==BigInt(expected))throw new Error('Source Order case changed');
 call(module.entries.releaseOrder,actual);
}
const d=integer('UInt32',64),large=integer('UInt64',(1n<<63n)+123n),zero=integer('UInt64',0n);
if(d.kind==='err'||large.kind==='err'||zero.kind==='err')throw new Error('Integers did not admit');
const generous=call(module.entries.makeLimits,d.value,large.value);
const exact=call(module.entries.readLimits,generous);
if(exact.maxBytes!==large.value)throw new Error('UInt64 limit lost precision');
const debug=call(module.entries.debugBool,true,generous);
const success=call(module.entries.project,debug);if(success.kind!=='ok')throw new Error('Debug rejected generous limits');
const exported=buffers.exportString(success.value);if(exported.kind!=='completed'||exported.value!=='true')throw new Error('Debug text changed');
if(buffers.release(success.value).kind!=='ok')throw new Error('Projected Text did not release');
const constrained=call(module.entries.makeLimits,d.value,zero.value);
const limited=call(module.entries.debugBool,true,constrained);
const failure=call(module.entries.project,limited);if(failure.kind!=='err')throw new Error('Debug failed to preserve SizeError');
call(module.entries.releaseError,failure.error);
for(const value of [debug,limited])call(module.entries.releaseResult,value);
for(const value of [generous,constrained])call(module.entries.releaseLimits,value);
if(module.close().kind!=='complete')throw new Error('Native generated module did not retire');
if(module.entries.compareBool.prepare(false,true).kind!=='err')throw new Error('Retired entry accepted arguments');
if(buffers.close().kind!=='ok'||store.close().kind!=='ok')throw new Error('Native memory owners did not close');
const closed=work.close();if(closed.kind!=='ok'||closed.value.liveBytes!==0n||closed.value.liveItems!==0n)throw new Error('Native generated calls retained ownership');
