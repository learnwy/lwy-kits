#ifndef LWY_APP_TEXT_H
#define LWY_APP_TEXT_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <lwy-app/value.h>
#ifdef __cplusplus
extern "C" {
#endif
#define LWY_TEXT_ABI_REVISION 1u
#define LWY_TEXT_UNICODE_VERSION "16.0.0"
typedef enum { LWY_TEXT_OK, LWY_TEXT_ARGUMENT, LWY_TEXT_ENCODING,
    LWY_TEXT_BOUNDS, LWY_TEXT_DOMAIN, LWY_TEXT_SIZE, LWY_TEXT_BUDGET,
    LWY_TEXT_ALLOCATION, LWY_TEXT_PATTERN } lwy_text_status;
typedef struct { const uint8_t *data; size_t size; } lwy_text_view;
typedef struct { uint64_t start, end; } lwy_text_span;
/* Environment outlives its outputs; serialized by the caller. Work is shared
 * across calls until explicitly reset by the host. Cleanup never allocates. */
typedef struct {
    lwy_value_allocator allocator;
    size_t max_bytes, max_items, live_bytes, peak_bytes;
    uint64_t work;
    size_t error_offset;
} lwy_text_env;
typedef struct { const uint8_t *data; size_t size; } lwy_text_buffer;
typedef struct { const lwy_text_span *data; size_t count; } lwy_text_spans;
typedef enum { LWY_TEXT_NFC, LWY_TEXT_NFD, LWY_TEXT_NFKC, LWY_TEXT_NFKD } lwy_text_form;
typedef enum { LWY_TEXT_LOWER, LWY_TEXT_UPPER, LWY_TEXT_FOLD } lwy_text_case;
void lwy_text_buffer_release(lwy_text_env *, lwy_text_buffer *);
void lwy_text_spans_release(lwy_text_env *, lwy_text_spans *);
bool lwy_text_scalar_valid(uint32_t);
lwy_text_status lwy_text_validate(lwy_text_env *, lwy_text_view, uint64_t *count);
lwy_text_status lwy_text_from_scalars(lwy_text_env *, const uint32_t *, size_t, lwy_text_buffer *);
/* Scalar and UTF16 vectors use native uint32_t/uint16_t elements in aligned buffers. */
lwy_text_status lwy_text_scalars(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_utf8_encode(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_utf8_decode(lwy_text_env *, lwy_text_view, bool lossy, lwy_text_buffer *);
lwy_text_status lwy_text_utf16_decode(lwy_text_env *, const uint16_t *, size_t, lwy_text_buffer *);
lwy_text_status lwy_text_utf16_encode(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_empty(lwy_text_env *, lwy_text_buffer *);
lwy_text_status lwy_text_scalar_count(lwy_text_env *, lwy_text_view, uint64_t *);
lwy_text_status lwy_text_utf8_count(lwy_text_env *, lwy_text_view, uint64_t *);
lwy_text_status lwy_text_grapheme_count(lwy_text_env *, lwy_text_view, uint64_t *);
lwy_text_status lwy_text_concat(lwy_text_env *, lwy_text_view, lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_starts_with(lwy_text_env *, lwy_text_view, lwy_text_view, bool *);
lwy_text_status lwy_text_ends_with(lwy_text_env *, lwy_text_view, lwy_text_view, bool *);
lwy_text_status lwy_text_contains(lwy_text_env *, lwy_text_view, lwy_text_view, bool *);
lwy_text_status lwy_text_at(lwy_text_env *, lwy_text_view, uint64_t, bool *, uint32_t *);
lwy_text_status lwy_text_slice(lwy_text_env *, lwy_text_view, lwy_text_span, lwy_text_buffer *);
lwy_text_status lwy_text_compare(lwy_text_env *, lwy_text_view, lwy_text_view, int *);
lwy_text_status lwy_text_find(lwy_text_env *, lwy_text_view, lwy_text_view,
    lwy_text_span, bool reverse, bool *, lwy_text_span *);
lwy_text_status lwy_text_join(lwy_text_env *, const lwy_text_view *, size_t,
    lwy_text_view separator, lwy_text_buffer *);
lwy_text_status lwy_text_repeat(lwy_text_env *, lwy_text_view, uint64_t, lwy_text_buffer *);
/* Split/graphemes return spans into the original immutable source. */
lwy_text_status lwy_text_split(lwy_text_env *, lwy_text_view, lwy_text_view, lwy_text_spans *);
lwy_text_status lwy_text_replace(lwy_text_env *, lwy_text_view, lwy_text_view,
    lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_trim(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
lwy_text_status lwy_text_normalize(lwy_text_env *, lwy_text_view, lwy_text_form, lwy_text_buffer *);
lwy_text_status lwy_text_is_normalized(lwy_text_env *, lwy_text_view, lwy_text_form, bool *);
lwy_text_status lwy_text_case_map(lwy_text_env *, lwy_text_view, lwy_text_case, lwy_text_buffer *);
lwy_text_status lwy_text_graphemes(lwy_text_env *, lwy_text_view, lwy_text_spans *);
lwy_text_status lwy_text_grapheme_slice(lwy_text_env *, lwy_text_view, lwy_text_span, lwy_text_buffer *);
lwy_text_status lwy_text_is_ascii(lwy_text_env *, lwy_text_view, bool *);
lwy_text_status lwy_text_escape_json(lwy_text_env *, lwy_text_view, lwy_text_buffer *);
/* Pure pointer-free canonical UTF8 payload port; no normalization. */
lwy_value_leaf_port lwy_text_string_leaf_port(void);
#ifdef __cplusplus
}
#endif
#endif
