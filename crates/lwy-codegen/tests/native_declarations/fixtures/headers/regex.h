#ifndef LWY_APP_REGEX_H
#define LWY_APP_REGEX_H
#include <lwy-app/text.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct lwy_regex lwy_regex;
typedef struct { bool ignore_case, multi_line, dot_all; } lwy_regex_options;
typedef struct { size_t max_states, max_captures, max_depth; } lwy_regex_limits;
/* All captures address the immutable original input. Slot 0 is the complete
 * match. Unmatched uses present=false; empty participating captures use true. */
typedef struct { bool present; lwy_text_span span; } lwy_regex_capture;
typedef struct { const lwy_regex_capture *captures; size_t count;
    lwy_text_buffer source; } lwy_regex_match;
typedef struct { const lwy_regex_match *data; size_t count; } lwy_regex_matches;
lwy_text_status lwy_regex_compile(lwy_text_env *, lwy_text_view, lwy_regex_options,
    lwy_regex_limits, lwy_regex **);
void lwy_regex_release(lwy_text_env *, lwy_regex **);
size_t lwy_regex_capture_count(const lwy_regex *);
/* Capture name is borrowed until regex release; empty view for unnamed slots. */
lwy_text_view lwy_regex_capture_name(const lwy_regex *, size_t);
lwy_text_status lwy_regex_find(lwy_text_env *, const lwy_regex *, lwy_text_view,
    lwy_text_span, bool *, lwy_regex_match *);
void lwy_regex_match_release(lwy_text_env *, lwy_regex_match *);
lwy_text_status lwy_regex_find_all(lwy_text_env *, const lwy_regex *, lwy_text_view, lwy_regex_matches *);
void lwy_regex_matches_release(lwy_text_env *, lwy_regex_matches *);
typedef lwy_text_status (*lwy_regex_replacement)(void *, lwy_text_env *,
    lwy_text_view original, const lwy_regex_match *, lwy_text_buffer *);
lwy_text_status lwy_regex_replace_all(lwy_text_env *, const lwy_regex *, lwy_text_view,
    lwy_regex_replacement, void *, lwy_text_buffer *);
lwy_text_status lwy_regex_escape_literal(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
/* Pointer-free compiled-expression leaf representation. It is an internal
 * ordinary-value contract, NOT source Serializable/Wire/StateData eligibility. */
#define LWY_REGEX_PAYLOAD_REVISION 1u
#define LWY_REGEX_GRAMMAR_REVISION 1u
#define LWY_REGEX_LEAF_REVISION UINT64_C(0x0010000000010001)
typedef struct {
    lwy_regex_options options;
    uint32_t expressions, terms, captures, program_states, depth;
} lwy_regex_payload_info;
/* Pure validator: no allocator/environment/cache, unaligned bytes permitted.
 * Debits work before each proportional traversal; info publishes only on success. */
lwy_value_status lwy_regex_payload_inspect(lwy_text_view,uint64_t *,lwy_regex_payload_info *);
lwy_value_leaf_port lwy_regex_leaf_port(void); /* equal=NULL; composite Eq stays unavailable. */
lwy_text_status lwy_regex_payload_encode(lwy_text_env *,const lwy_regex *,lwy_text_buffer *);
lwy_text_status lwy_regex_payload_open(lwy_text_env *,lwy_text_view,lwy_regex_limits,lwy_regex **);
typedef struct { lwy_text_status text_status; lwy_value_status value_status; } lwy_regex_value_status;
typedef struct { lwy_regex_value_status status; lwy_value value; } lwy_regex_value_result;
/* type must be a generated Leaf schema registered with lwy_regex_leaf_port().
 * Retain/construct/group_capture/release use unmodified Value ABI1. */
lwy_regex_value_result lwy_regex_value_from_compiled(lwy_text_env *,lwy_value_context *,
    lwy_value_type,const lwy_regex *);
lwy_regex_value_result lwy_regex_value_compile(lwy_text_env *,lwy_value_context *,
    lwy_value_type,lwy_text_view,lwy_regex_options,lwy_regex_limits);
lwy_regex_value_status lwy_regex_value_open(lwy_text_env *,lwy_value_context *,lwy_value,
    lwy_value_type,lwy_regex_limits,lwy_regex **);
#ifdef __cplusplus
}
#endif
#endif
