// Exact generated nominal tags retain UInt32 and reject foreign module instances.
import { Work,Store } from '@learnwy/app-core/values';
import { Buffers,boolValueType,fixedIntegerType,unitValueType } from '@learnwy/app-core/std';
import { bindGeneratedHostModuleV1 } from '@learnwy/app-core/runtime';
import type { GeneratedBindingLimitsV1,GeneratedHostLeafV1 } from '@learnwy/app-core/runtime';
import { createLwyTypes,generated } from 'synthetic';
const boolean={id:'H.bool',revision:'1'},choice={id:'H.choice',revision:'1'},ordinal={id:'H.ordinal',revision:'1'},unit={id:'H.unit',revision:'1'};
function memory(){
const opened=Work.open({funded:100_000_000n,maxScopes:128,maxDepth:64,liveBytes:100_000_000n,liveItems:100_000n},{cancelled:()=>false,admit:()=>true,released:()=>undefined});
if(opened.kind!=='ok')throw new Error('Work did not open');const work=opened.value;
const store=new Store(work,{nodes:10_000n,edges:10_000n,payloadBytes:1_000_000n,references:10_000n});
const buffers=new Buffers(work,{outputBytes:1_000_000n,references:10_000n});
if(store.register([unitValueType(unit),boolValueType(boolean),fixedIntegerType(ordinal,'UInt32'),{...choice,shape:{kind:'sum',cases:[{name:'red',members:[]},{name:'green',members:[]},{name:'blue',members:[]}]},derives:[]}]).kind!=='ok')throw new Error('Types did not register');
 return {work,store,buffers};
}
const primary=memory(),other=memory();
const limits:GeneratedBindingLimitsV1={entries:16,frames:16,contexts:32,callbackTickets:2,cleanupItems:16,argumentOffers:16,bindingBytes:2_097_152n,completionAccess:{completion_reads:2,final_report_reads:2,views_per_read:2}};
function open(owners:ReturnType<typeof memory>){return bindGeneratedHostModuleV1(owners,limits,(binder)=>{
 const owners=createLwyTypes(binder,{types:{LType_S0:boolean,LHTagChoice_S1:choice,LSupport_S0:ordinal},optionalFields:{},optionalCases:{},tupleNames:{}});if(owners.kind==='err')return owners;
 const unitRepresentation=binder.unit(unit);if(unitRepresentation.kind==='err')return unitRepresentation;
 return generated.createModule(binder,{owners:owners.value,definitions:r=>({
  red:{key:'H.red',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[],result:r.LHTagChoice_S1},
  green:{key:'H.green',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[],result:r.LHTagChoice_S1},
  blue:{key:'H.blue',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[],result:r.LHTagChoice_S1},
  cloneValue:{key:'H.clone',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[{mode:'borrow',representation:r.LHTagChoice_S1.argumentRepresentation}],result:r.LHTagChoice_S1},
  releaseValue:{key:'H.release',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[{mode:'own',representation:r.LHTagChoice_S1.argumentRepresentation}],result:unitRepresentation.value},
  projectValue:{key:'H.tag',origin:'H.fixture',profile:'H.profile',contract:'H.body',arguments:[{mode:'borrow',representation:r.LHTagChoice_S1.argumentRepresentation}],result:r.LSupport_S0},
 }),helpers:()=>({})});
});}
const first=open(primary),second=open(other);if(first.kind!=='completed'||first.value.kind!=='ok'||second.kind!=='completed'||second.value.kind!=='ok')throw new Error(`Generated tag modules did not bind: ${JSON.stringify(first)} / ${JSON.stringify(second)}`);
const module=first.value.value,foreign=second.value.value;
function call<A extends readonly unknown[],R>(entry:GeneratedHostLeafV1<A,R>,...args:A):R{const offered=entry.prepare(...args);if(offered.kind!=='ok'||offered.value.kind!=='completed')throw new Error('Offer failed');const result=module.call(entry,offered.value.value);if(result.kind!=='ok'||result.value.kind!=='completed')throw new Error('Tag call failed');return result.value.value;}
const red=call(module.entries.red),green=call(module.entries.green),blue=call(module.entries.blue);
for(const[value,index]of [[red,0],[green,1],[blue,2]]as const){if(BigInt(call(module.entries.projectValue,value))!==BigInt(index))throw new Error('Ordinal changed');if(foreign.entries.projectValue.prepare(value).kind!=='err')throw new Error('Foreign nominal accepted');call(module.entries.releaseValue,value);}
if(Reflect.apply(module.entries.projectValue.prepare,module.entries.projectValue,[{}]).kind!=='err')throw new Error('Forged nominal accepted');
if(module.close().kind!=='complete'||foreign.close().kind!=='complete')throw new Error('Tag modules did not retire');
for(const owners of [primary,other]){
 if(owners.buffers.close().kind!=='ok'||owners.store.close().kind!=='ok')throw new Error('Memory owners did not close');
 const closed=owners.work.close();if(closed.kind!=='ok'||closed.value.liveBytes!==0n||closed.value.liveItems!==0n)throw new Error('Tag calls retained ownership');
}
