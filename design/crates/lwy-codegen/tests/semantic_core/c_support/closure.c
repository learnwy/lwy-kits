#include "@HEADER@"
#include <assert.h>
#include <stdalign.h>
#include <stdlib.h>
#include <string.h>
static void *allocate(void *state,size_t size){(void)state;return malloc(size);}
static void deallocate(void *state,void *p,size_t size){(void)state;(void)size;free(p);}
int main(void){
 lwy_value_config config={.abi_revision=LWY_VALUE_ABI_REVISION,.owner=2202,.max_bytes=1048576,.max_nodes=1,.max_items=1024,.max_types=16,.max_retains=100,.equality_steps=100000,.allocator={NULL,allocate,deallocate}};
 lwy_value_context_result opened=lwy_value_context_open(&config);assert(opened.status==LWY_VALUE_OK);
 assert(@REGISTER@(opened.context)==LWY_VALUE_OK);
 @BODY@
 assert(lwy_value_context_close(&opened.context)==LWY_VALUE_OK);
 return 0;
}
