#include "@HEADER@"
#include <assert.h>
#include <stdio.h>
#include <stdalign.h>
#include <stdlib.h>
#include <string.h>
static void *allocate(void *state,size_t size){(void)state;return malloc(size);}
static void deallocate(void *state,void *p,size_t size){(void)state;(void)size;free(p);}
static lwy_text_view text_view(const char *s){return (lwy_text_view){(const uint8_t *)s,strlen(s)};}
static void exact(lwy_text_buffer b,const char *expected){assert(b.size==strlen(expected));assert(memcmp(b.data,expected,b.size)==0);}
static bool cancelled(void *state){(void)state;return true;}
static lwy_json_limits limits(void){return (lwy_json_limits){.max_bytes=1048576,.max_depth=256,.max_items=100000,.max_number_digits=100000,.work=10000000};}
#define CTX opened.context,&json
#define NUM(expression) do {lwy_numeric_value_status status=(expression);assert(status.numeric==LWY_NUM_OK && status.value==LWY_VALUE_OK);}while(0)
static lwy_value keep[256];static size_t kept;
static lwy_value hold(lwy_value value){assert(value.owner && kept<256);keep[kept++]=value;return value;}
static lwy_value good_at(lwy_value_result r,unsigned line){if(r.status!=LWY_VALUE_OK)fprintf(stderr,"generated constructor failed: line %u status %u\n",line,(unsigned)r.status);assert(r.status==LWY_VALUE_OK);return hold(r.value);}
#define good(expression) good_at((expression),__LINE__)
static lwy_value_result captured(lwy_value_context *context,lwy_value_group group,const lwy_value *args,size_t count){(void)args;assert(count==0);return lwy_value_group_capture(context,group,0);}
typedef struct{lwy_value_type nominal,string;} factory_state;
static lwy_json_status to_wire(lwy_json_env *env,void *state,lwy_value input,lwy_value *output){
 if(lwy_json_work(env,1)!=LWY_JSON_OK)return env->status;
 factory_state *s=state;lwy_value_result r=lwy_value_child(env->values,input,s->nominal,0);
 if(r.status!=LWY_VALUE_OK)return LWY_JSON_FOREIGN;*output=r.value;return LWY_JSON_OK;
}
static lwy_json_status from_wire(lwy_json_env *env,void *state,lwy_value input,lwy_value *output){
 if(lwy_json_work(env,1)!=LWY_JSON_OK)return env->status;
 factory_state *s=state;const void *bytes=NULL;size_t size=0;
 if(lwy_value_leaf_view(env->values,input,s->string,&bytes,&size)!=LWY_VALUE_OK)return LWY_JSON_FOREIGN;
 if(size==0 || ((const unsigned char *)bytes)[0]!='U')return LWY_JSON_RANGE;
 lwy_value_result r=lwy_value_construct(env->values,s->nominal,0,&input,1);
 if(r.status!=LWY_VALUE_OK)return LWY_JSON_FOREIGN;*output=r.value;return LWY_JSON_OK;
}
int main(void){
 lwy_value_allocator allocator={NULL,allocate,deallocate};
 lwy_value_config config={.abi_revision=LWY_VALUE_ABI_REVISION,.owner=2201,.max_bytes=67108864,.max_nodes=100000,.max_items=500000,.max_types=256,.max_retains=100000,.equality_steps=10000000,.allocator=allocator};
 lwy_value_context_result opened=lwy_value_context_open(&config);assert(opened.status==LWY_VALUE_OK);
 alignas(max_align_t) static unsigned char storage[4194304];lwy_num_arena numbers;
 assert(lwy_num_arena_init(&numbers,storage,sizeof storage,4096,1048576,LWY_NUMERIC_STACK_BYTES,100000000)==LWY_NUM_OK);
 lwy_text_env text={.allocator=allocator,.max_bytes=16777216,.max_items=500000,.work=100000000};lwy_json_env json;
 assert(lwy_json_init(&json,opened.context,&numbers,&text,100,1)==LWY_JSON_OK);
 assert(@REGISTER@(CTX)==LWY_VALUE_OK);
 lwy_value dec={0};lwy_num_decimal decimal={.coefficient={.limbs=(const uint32_t[]){1,2097152},.count=2,.negative=false},.scale=0};
 NUM(@DECIMAL@(CTX,&numbers,(lwy_num_value){.kind=LWY_NUM_DECIMAL,.value.decimal=decimal},&dec));hold(dec);
 lwy_value max={0};NUM(@U64@(CTX,&numbers,(lwy_num_value){.kind=LWY_NUM_U64,.value.bits=UINT64_MAX},&max));hold(max);
 lwy_value leaf=good(@TREE_LEAF@(CTX,dec));lwy_value children=good(@TREE_LIST@(CTX,0,&leaf,1));lwy_value branch=good(@TREE_BRANCH@(CTX,children));
 lwy_value clone=good(@TREE_CLONE@(CTX,branch));(void)clone;
 @TREE_PAYLOAD@ payload={0};assert(@TREE_READ@(CTX,leaf,&payload)==LWY_VALUE_OK);hold(payload.field_0.value);
 @TREE_BUNDLE@ tree={0};lwy_json_begin(&json,limits());assert(@TREE_OPEN@(&json,&tree,0,NULL,0)==LWY_JSON_OK);
 lwy_text_buffer encoded={0};assert(@TREE_ENCODE@(&json,&tree,branch,&encoded)==LWY_JSON_OK);
 exact(encoded,"{\"kind\":\"branch\",\"children\":[{\"kind\":\"leaf\",\"value\":\"9.007199254740993e15\"}]}");
 lwy_value decoded={0};assert(@TREE_DECODE@(&json,&tree,(lwy_text_view){encoded.data,encoded.size},&decoded)==LWY_JSON_OK);hold(decoded);lwy_text_buffer_release(&text,&encoded);
 lwy_value_equality equality=lwy_value_equal(opened.context,branch,decoded);assert(equality.status==LWY_VALUE_OK && equality.equal);
 @TREE_CLOSE@(&json,&tree);
 lwy_value absent=good(@PATCH@(CTX,false,(lwy_value){0},false,(lwy_value){0},max));
 lwy_value null=good(@NULLABLE@(CTX,0,NULL,0));lwy_value present=good(@PATCH@(CTX,true,null,false,(lwy_value){0},max));
 @PATCH_BUNDLE@ patch={0};lwy_json_begin(&json,limits());assert(@PATCH_OPEN@(&json,&patch,1,NULL,0)==LWY_JSON_OK);
 assert(@PATCH_ENCODE@(&json,&patch,absent,&encoded)==LWY_JSON_OK);exact(encoded,"{\"revision\":\"18446744073709551615\"}");lwy_text_buffer_release(&text,&encoded);
 assert(@PATCH_ENCODE@(&json,&patch,present,&encoded)==LWY_JSON_OK);exact(encoded,"{\"name\":null,\"revision\":\"18446744073709551615\"}");lwy_text_buffer_release(&text,&encoded);
 lwy_value raw_json={0};assert(lwy_json_parse(&json,text_view("{\"n\":9007199254740993.125}"),&raw_json)==LWY_JSON_OK);hold(raw_json);
 lwy_value json_patch=good(@PATCH@(CTX,false,(lwy_value){0},true,raw_json,max));assert(@PATCH_ENCODE@(&json,&patch,json_patch,&encoded)==LWY_JSON_OK);exact(encoded,"{\"payload\":{\"n\":9007199254740993.125},\"revision\":\"18446744073709551615\"}");lwy_text_buffer_release(&text,&encoded);
 @PATCH_CLOSE@(&json,&patch);
 good(@ARRAY0@(CTX,0,NULL,0));good(@NEVER_ARRAY0@(CTX,0,NULL,0));
 assert(@ARRAY0@(CTX,0,&max,1).status!=LWY_VALUE_OK);
 lwy_value boolean=good(@BOOL@(CTX,true));lwy_value legacy_value=good(@LEGACY@(CTX,boolean));
 for(uint32_t lane=2;lane<=4;lane++){@LEGACY_BUNDLE@ legacy={0};lwy_json_begin(&json,limits());assert(@LEGACY_OPEN@(&json,&legacy,lane,NULL,0)==LWY_JSON_OK);assert(@LEGACY_ENCODE@(&json,&legacy,legacy_value,&encoded)==LWY_JSON_OK);exact(encoded,"{\"enabled\":true}");lwy_text_buffer_release(&text,&encoded);@LEGACY_CLOSE@(&json,&legacy);}
 @PRIVATE_BUNDLE@ private_value={0};lwy_json_begin(&json,limits());assert(@PRIVATE_OPEN@(&json,&private_value,5,NULL,0)!=LWY_JSON_OK);
 const lwy_schema_descriptor *descriptor=&private_value.data.p5.schema;const lwy_schema_node *nominal=&descriptor->definitions[descriptor->root];
 assert(nominal->kind==LWY_SCHEMA_NEWTYPE && nominal->conversion_revision==7);
 factory_state state={nominal->value_type,descriptor->definitions[nominal->first].value_type};
 lwy_codec_factory factory={.module=nominal->owner_module,.name=nominal->name,.revision=nominal->conversion_revision,.to_wire=to_wire,.from_wire=from_wire,.state=&state,.to_wire_symbol=nominal->to_wire_symbol,.from_wire_symbol=nominal->from_wire_symbol};
 lwy_json_begin(&json,limits());assert(@PRIVATE_OPEN@(&json,&private_value,5,&factory,1)==LWY_JSON_OK);
 lwy_value user={0};assert(@PRIVATE_DECODE@(&json,&private_value,text_view("\"User42\""),&user)==LWY_JSON_OK);hold(user);
 assert(@PRIVATE_ENCODE@(&json,&private_value,user,&encoded)==LWY_JSON_OK);exact(encoded,"\"User42\"");lwy_text_buffer_release(&text,&encoded);
 lwy_value rejected={0};assert(@PRIVATE_DECODE@(&json,&private_value,text_view("\"bad\""),&rejected)==LWY_JSON_RANGE && rejected.owner==0);@PRIVATE_CLOSE@(&json,&private_value);
 factory.revision=8;lwy_json_begin(&json,limits());assert(@PRIVATE_OPEN@(&json,&private_value,5,&factory,1)!=LWY_JSON_OK);
 good(@STRING@(CTX,"A\0B",3));good(@SCALAR@(CTX,"\xF0\x9F\x98\x80",4));assert(@SCALAR@(CTX,"ab",2).status!=LWY_VALUE_OK);
 const unsigned char raw[]={0xff,0,0xfe};good(@BYTES@(CTX,raw,sizeof raw));
 lwy_regex_value_result regex=@REGEX@(CTX,&text,text_view("(a|b)+"),(lwy_regex_options){0},(lwy_regex_limits){1024,32,128});assert(regex.status.text_status==LWY_TEXT_OK && regex.status.value_status==LWY_VALUE_OK);hold(regex.value);
 assert(lwy_value_equal(opened.context,regex.value,regex.value).status==LWY_VALUE_NOT_EQUATABLE);
 lwy_value duration={0};NUM(@DURATION@(CTX,&numbers,-1,&duration));hold(duration);
 lwy_value floating={0};NUM(@FLOAT@(CTX,&numbers,(lwy_num_value){.kind=LWY_NUM_F64,.value.bits=UINT64_C(0x8000000000000000)},&floating));hold(floating);
 lwy_value wrong={0};lwy_numeric_value_status wrong_status=lwy_numeric_value_box_v1(opened.context,&numbers,@I32_TYPE@,LWY_NUM_I64,(lwy_num_value){.kind=LWY_NUM_I64,.value.bits=1},&wrong);assert(wrong_status.value!=LWY_VALUE_OK && wrong.owner==0);
 lwy_value_code code={@FUNCTION_TYPE@,captured};lwy_value_group_result group=lwy_value_group_create(opened.context,&dec,1,&code,1);assert(group.status==LWY_VALUE_OK);
 lwy_value function=good(@CALLABLE@(CTX,group.group,0));assert(lwy_value_group_release(opened.context,&group.group)==LWY_VALUE_OK);lwy_value_result answer=lwy_value_call(opened.context,function,@FUNCTION_TYPE@,NULL,0);assert(answer.status==LWY_VALUE_OK);hold(answer.value);assert(lwy_value_equal(opened.context,answer.value,dec).equal);

 @EXTRA_CODECS@
 @NUMERIC_CASES@
 @RANGES@
 lwy_value native_string=good(@STRING@(CTX,"native",6));assert(@VALIDATE_EXPORT@(CTX,&max,&native_string)==LWY_VALUE_OK);assert(@VALIDATE_EXPORT@(CTX,&native_string,&max)==LWY_VALUE_TYPE);
 lwy_value codec_value=good(@CODEC_VALUE@(CTX,0,NULL,0));@TREE_BUNDLE@ typed_codec={0};lwy_json_begin(&json,limits());assert(@CODEC_OPEN@(&json,&typed_codec,codec_value,NULL,0)==LWY_JSON_OK);@TREE_CLOSE@(&json,&typed_codec);
 lwy_num_value zero_native;NUM(@FLOAT_VIEW@(CTX,&numbers,floating,&zero_native));assert(zero_native.kind==LWY_NUM_F64 && zero_native.value.bits==0);
 const void *payload_bytes=NULL;size_t payload_size=0;assert(lwy_value_leaf_view(opened.context,max,@U64_TYPE@,&payload_bytes,&payload_size)==LWY_VALUE_OK);lwy_value_result forged=lwy_value_leaf(opened.context,@I32_TYPE@,payload_bytes,payload_size);assert(forged.status!=LWY_VALUE_OK && forged.value.owner==0);
 const unsigned char invalid_regex[]={0,0,0,0};forged=lwy_value_leaf(opened.context,@REGEX_TYPE@,invalid_regex,sizeof invalid_regex);assert(forged.status!=LWY_VALUE_OK && forged.value.owner==0);
 lwy_value_result deep=@TREE_CLONE@(CTX,leaf);assert(deep.status==LWY_VALUE_OK);lwy_value current=deep.value;
 for(size_t depth=0;depth<10000;depth++){lwy_value_result list=@TREE_LIST@(CTX,0,&current,1);assert(list.status==LWY_VALUE_OK);lwy_value_result next=@TREE_BRANCH@(CTX,list.value);assert(next.status==LWY_VALUE_OK);assert(lwy_value_release(opened.context,&list.value)==LWY_VALUE_OK);assert(lwy_value_release(opened.context,&current)==LWY_VALUE_OK);current=next.value;}hold(current);
 lwy_json_begin(&json,limits());assert(@TREE_OPEN@(&json,&tree,0,NULL,0)==LWY_JSON_OK);lwy_json_limits cancelled_limits=limits();cancelled_limits.cancelled=cancelled;lwy_json_begin(&json,cancelled_limits);assert(@TREE_DECODE@(&json,&tree,text_view("{}"),&rejected)==LWY_JSON_CANCELLED && rejected.owner==0);
 lwy_json_limits tiny=limits();tiny.work=1;lwy_json_begin(&json,tiny);assert(@TREE_DECODE@(&json,&tree,text_view("{\"kind\":\"leaf\",\"value\":\"1e0\"}"),&rejected)==LWY_JSON_BUDGET && rejected.owner==0);@TREE_CLOSE@(&json,&tree);
 lwy_json_end(&json);
 while(kept){assert(lwy_value_release(opened.context,&keep[--kept])==LWY_VALUE_OK);}
 assert(lwy_value_context_close(&opened.context)==LWY_VALUE_OK);
 assert(text.live_bytes==0);
 return 0;
}
