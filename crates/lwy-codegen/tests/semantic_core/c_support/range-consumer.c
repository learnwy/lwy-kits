#include "@HEADER@"
#include <assert.h>
#include <stdalign.h>
#include <stdlib.h>
#include <string.h>
static void *allocate(void *state,size_t size){return *(bool *)state?NULL:malloc(size);}
static void deallocate(void *state,void *p,size_t size){(void)state;(void)size;free(p);}
#define NUM(expression) do {lwy_numeric_value_status status=(expression);assert(status.numeric==LWY_NUM_OK && status.value==LWY_VALUE_OK);}while(0)
static lwy_value keep[256];static size_t kept;
static lwy_value hold(lwy_value value){assert(value.owner && kept<256);keep[kept++]=value;return value;}
static lwy_value good(lwy_value_result r){assert(r.status==LWY_VALUE_OK);return hold(r.value);}
static lwy_value_result captured(lwy_value_context *context,lwy_value_group group,const lwy_value *args,size_t count){(void)args;assert(count==0);return lwy_value_group_capture(context,group,0);}
#define RANGE_ALLOCATOR_TEST
int main(void){
 bool failAllocation=false;
 lwy_value_config config={.abi_revision=LWY_VALUE_ABI_REVISION,.owner=2224,.max_bytes=1048576,.max_nodes=2048,.max_items=4096,.max_types=128,.max_retains=10000,.equality_steps=1000000,.allocator={&failAllocation,allocate,deallocate}};
 lwy_value_context_result opened=lwy_value_context_open(&config);assert(opened.status==LWY_VALUE_OK);
 alignas(max_align_t) static unsigned char memory[1048576];lwy_num_arena numbers;
 assert(lwy_num_arena_init(&numbers,memory,sizeof memory,1024,65536,LWY_NUMERIC_STACK_BYTES,10000000)==LWY_NUM_OK);
 assert(@REGISTER@(opened.context)==LWY_VALUE_OK);
 @RANGES@
 while(kept){assert(lwy_value_release(opened.context,&keep[--kept])==LWY_VALUE_OK);}
 assert(lwy_value_context_close(&opened.context)==LWY_VALUE_OK);
 return 0;
}
