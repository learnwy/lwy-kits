 {
 typedef lwy_numeric_value_status (*range_pack)(lwy_value_context * @RANGE_ENV_TYPE@,lwy_num_arena *,lwy_num_range,lwy_value *);
 typedef lwy_numeric_value_status (*range_view)(lwy_value_context * @RANGE_ENV_TYPE@,lwy_num_arena *,lwy_value,lwy_num_range *);
 const struct {lwy_num_kind kind;lwy_num_integer_type integer;range_pack pack;range_view view;lwy_value_type type;} cases[]={
 @RANGE_ROWS@
 };
 lwy_value ranges[8];
 for(size_t i=0;i<8;i++){
  lwy_num_range_result sequence=lwy_num_range_new(&numbers,cases[i].integer,1,7,2);assert(sequence.status==LWY_NUM_OK && sequence.value.count==3);
  lwy_value value={0};NUM(cases[i].pack(@RCTX@,&numbers,sequence.value,&value));ranges[i]=hold(value);
  lwy_num_range native;NUM(cases[i].view(@RCTX@,&numbers,value,&native));assert(native.type.width==cases[i].integer.width && native.type.is_signed==cases[i].integer.is_signed && native.first==1 && native.count==3 && native.magnitude==2 && !native.descending);
  lwy_num_integer_result element=lwy_num_range_at(&numbers,native,2);assert(element.status==LWY_NUM_OK && element.bits==5);
  lwy_num_range_result reverse=lwy_num_range_reverse(&numbers,native);assert(reverse.status==LWY_NUM_OK && reverse.value.first==5 && reverse.value.count==3 && reverse.value.descending);
  lwy_value reversed={0};NUM(cases[i].pack(@RCTX@,&numbers,reverse.value,&reversed));hold(reversed);NUM(cases[i].view(@RCTX@,&numbers,reversed,&native));element=lwy_num_range_at(&numbers,native,2);assert(element.status==LWY_NUM_OK && element.bits==1);
  lwy_num_range_result empty=lwy_num_range_new(&numbers,cases[i].integer,7,1,2);assert(empty.status==LWY_NUM_OK && empty.value.count==0);
  lwy_value empty_value={0};NUM(cases[i].pack(@RCTX@,&numbers,empty.value,&empty_value));hold(empty_value);NUM(cases[i].view(@RCTX@,&numbers,empty_value,&native));assert(native.count==0 && native.first==7 && native.magnitude==2);
  lwy_num_range_result one=lwy_num_range_new(&numbers,cases[i].integer,1,2,2);assert(one.status==LWY_NUM_OK && one.value.count==1);
  lwy_value singleton={0};NUM(cases[i].pack(@RCTX@,&numbers,one.value,&singleton));hold(singleton);NUM(cases[i].view(@RCTX@,&numbers,singleton,&native));assert(native.count==1 && native.first==1 && native.magnitude==2);
  assert(lwy_value_equal(opened.context,value,value).status==LWY_VALUE_NOT_EQUATABLE);
 }
 lwy_num_range_result extreme=lwy_num_range_new(&numbers,(lwy_num_integer_type){64,true},UINT64_C(0x7fffffffffffffff),UINT64_C(0x8000000000000000),INT64_MIN);
 assert(extreme.status==LWY_NUM_OK && extreme.value.count==2 && extreme.value.magnitude==UINT64_C(0x8000000000000000) && extreme.value.descending);
 lwy_num_range_result extreme_reverse=lwy_num_range_reverse(&numbers,extreme.value);assert(extreme_reverse.status==LWY_NUM_OK && extreme_reverse.value.first==UINT64_MAX && !extreme_reverse.value.descending);
 lwy_value extreme_value={0};NUM(cases[3].pack(@RCTX@,&numbers,extreme_reverse.value,&extreme_value));hold(extreme_value);lwy_num_range native_extreme;
 NUM(cases[3].view(@RCTX@,&numbers,extreme_value,&native_extreme));lwy_num_integer_result last=lwy_num_range_at(&numbers,native_extreme,1);assert(last.status==LWY_NUM_OK && last.bits==UINT64_C(0x7fffffffffffffff));
 const void *raw=NULL;size_t size=0;assert(lwy_value_leaf_view(opened.context,ranges[0],cases[0].type,&raw,&size)==LWY_VALUE_OK && size==32);
 unsigned char frame[33]={0};memcpy(frame,raw,32);
 lwy_value_result wrong=lwy_value_leaf(opened.context,cases[4].type,frame,32);assert(wrong.status!=LWY_VALUE_OK && wrong.value.owner==0);
 for(size_t n=31;n<=33;n+=2){wrong=lwy_value_leaf(opened.context,cases[0].type,frame,n);assert(wrong.status!=LWY_VALUE_OK && wrong.value.owner==0);}
 for(size_t offset=0;offset<8;offset++){
  memcpy(frame,raw,32);frame[offset]=(unsigned char)(offset==2?2:255);wrong=lwy_value_leaf(opened.context,cases[0].type,frame,32);assert(wrong.status!=LWY_VALUE_OK && wrong.value.owner==0);
 }
 memcpy(frame,raw,32);frame[16]=255;wrong=lwy_value_leaf(opened.context,cases[0].type,frame,32);assert(wrong.status!=LWY_VALUE_OK && wrong.value.owner==0);
 memcpy(frame,raw,32);frame[9]=1;wrong=lwy_value_leaf(opened.context,cases[0].type,frame,32);assert(wrong.status!=LWY_VALUE_OK && wrong.value.owner==0);
 lwy_num_range_result sequence=lwy_num_range_new(&numbers,cases[6].integer,1,7,2);assert(sequence.status==LWY_NUM_OK);
 lwy_value creator={0};NUM(cases[6].pack(@RCTX@,&numbers,sequence.value,&creator));
 lwy_value record=good(@RANGE_RECORD@(@RCTX@,creator));lwy_value list=good(@RANGE_LIST@(@RCTX@,0,&creator,1));
 assert(lwy_value_equal(opened.context,record,record).status==LWY_VALUE_NOT_EQUATABLE);assert(lwy_value_equal(opened.context,list,list).status==LWY_VALUE_NOT_EQUATABLE);
 lwy_value_code code={@RANGE_FUNCTION_TYPE@,captured};lwy_value_group_result group=lwy_value_group_create(opened.context,&creator,1,&code,1);assert(group.status==LWY_VALUE_OK);
 lwy_value function=good(@RANGE_FUNCTION@(@RCTX@,group.group,0));assert(lwy_value_group_release(opened.context,&group.group)==LWY_VALUE_OK);assert(lwy_value_release(opened.context,&creator)==LWY_VALUE_OK);
 lwy_value child={0};assert(@RANGE_LIST_READ@(@RCTX@,list,0,&child,NULL,NULL)==LWY_VALUE_OK);hold(child);lwy_num_range from_container;NUM(cases[6].view(@RCTX@,&numbers,child,&from_container));assert(from_container.first==1 && from_container.count==3);
 @RANGE_PRESENCE@ field=@RANGE_FIELD@(@RCTX@,record);assert(field.status==LWY_VALUE_OK && field.present);hold(field.value);NUM(cases[6].view(@RCTX@,&numbers,field.value,&from_container));assert(from_container.first==1 && from_container.count==3);
 lwy_value_result answer=@RANGE_CALL@(@RCTX@,function,NULL,0);assert(answer.status==LWY_VALUE_OK);
 alignas(max_align_t) unsigned char local_memory[131072];lwy_num_arena local;
 assert(lwy_num_arena_init(&local,local_memory,sizeof local_memory,64,65536,LWY_NUMERIC_STACK_BYTES,1000000)==LWY_NUM_OK);
 lwy_num_range independent;NUM(cases[6].view(@RCTX@,&local,answer.value,&independent));assert(lwy_value_release(opened.context,&answer.value)==LWY_VALUE_OK);uint64_t remaining=local.work_left;assert(lwy_num_reset(&local,0)==LWY_NUM_OK && local.work_left==remaining);assert(independent.first==1 && independent.count==3 && independent.magnitude==2);
 lwy_value sentinel=ranges[6],out=sentinel;local.work_left=1;
 lwy_numeric_value_status budget=cases[6].pack(@RCTX@,&local,sequence.value,&out);assert(budget.numeric==LWY_NUM_BUDGET && memcmp(&out,&sentinel,sizeof out)==0 && local.status==LWY_NUM_BUDGET);
 uint64_t spent=local.work_used;budget=cases[6].pack(@RCTX@,&local,sequence.value,&out);assert(budget.numeric==LWY_NUM_BUDGET && local.work_used==spent && memcmp(&out,&sentinel,sizeof out)==0);
 assert(lwy_num_reset(&local,0)==LWY_NUM_OK);local.work_left=1000000;
 lwy_num_range invalid=sequence.value;invalid.type.width=64;
 lwy_numeric_value_status invalid_status=cases[6].pack(@RCTX@,&local,invalid,&out);assert(invalid_status.numeric==LWY_NUM_INVALID && memcmp(&out,&sentinel,sizeof out)==0);
 #ifdef RANGE_ALLOCATOR_TEST
 failAllocation=true;out=sentinel;lwy_numeric_value_status allocation=cases[6].pack(@RCTX@,&numbers,sequence.value,&out);failAllocation=false;assert(allocation.value==LWY_VALUE_ALLOCATION && memcmp(&out,&sentinel,sizeof out)==0);
 #endif
 }
