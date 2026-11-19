 lwy_value word=good(@STRING@(CTX,"s",1));lwy_value integer={0};NUM(@I32@(CTX,&numbers,(lwy_num_value){.kind=LWY_NUM_I32,.value.bits=7},&integer));hold(integer);
 lwy_value pairs[]={word,max};lwy_value string_map=good(@MAP_STRING@(CTX,0,pairs,2));
 lwy_value duplicate_pairs[]={word,max,word,max};assert(@MAP_STRING@(CTX,0,duplicate_pairs,4).status==LWY_VALUE_DUPLICATE);
 lwy_value entry_pairs[]={integer,word};lwy_value entry_map=good(@MAP_ENTRY@(CTX,0,entry_pairs,2));
 lwy_value repeated[]={word,word};lwy_value set=good(@SET@(CTX,0,repeated,2));
 lwy_value tuple_items[]={max,word};lwy_value tuple=good(@TUPLE@(CTX,0,tuple_items,2));
 lwy_value option=good(@OPTION@(CTX,1,&word,1));lwy_value presence=good(@PRESENCE@(CTX,1,&word,1));lwy_value result=good(@RESULT@(CTX,0,&max,1));lwy_value denied=good(@OUTCOME@(CTX,2,NULL,0));
 @MATRIX_TESTS@
