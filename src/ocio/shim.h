/* The C interface over OpenColorIO that src/ocio/ffi.rs binds. Every
 * call catches OCIO's exceptions: a failure returns NULL (or nonzero) and,
 * when `err` is given, a message in *err. Strings returned are malloc'd:
 * free them with arclight_ocio_free_string. */
#ifndef ARCLIGHT_OCIO_SHIM_H
#define ARCLIGHT_OCIO_SHIM_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct ArclightOcioConfig ArclightOcioConfig;
typedef struct ArclightOcioProcessor ArclightOcioProcessor;

void arclight_ocio_free_string(char *s);

/* The library's version, e.g. "2.6.0". */
char *arclight_ocio_version(void);
/* A config name made exact: "ocio://cg-config-latest" (or "ocio://default")
 * to the built-in config it stands for; anything else as it is. */
char *arclight_ocio_resolve(const char *name, char **err);
/* The built-in configs, one a line: "ocio://<name>\t<UI name>". */
char *arclight_ocio_builtins(void);

/* A config from a file path or an "ocio://" built-in name. */
ArclightOcioConfig *arclight_ocio_config_open(const char *name, char **err);
void arclight_ocio_config_free(ArclightOcioConfig *c);
/* Lists, one item a line: 0 color spaces, 1 displays, 2 the views of
 * `display`, 3 roles as "role\tcolor space". */
char *arclight_ocio_config_list(const ArclightOcioConfig *c, int what, const char *display);
/* The default display, or (with a display) its default view. */
char *arclight_ocio_config_default_view(const ArclightOcioConfig *c, const char *display);

/* src → dst color spaces; or src → (display, view). */
ArclightOcioProcessor *arclight_ocio_processor(const ArclightOcioConfig *c, const char *src, const char *dst, char **err);
ArclightOcioProcessor *arclight_ocio_view_processor(const ArclightOcioConfig *c, const char *src, const char *display, const char *view, char **err);
void arclight_ocio_processor_free(ArclightOcioProcessor *p);
/* Apply in place to `n` RGBA float pixels (alpha untouched). */
int arclight_ocio_apply(const ArclightOcioProcessor *p, float *rgba, size_t n, char **err);

#ifdef __cplusplus
}
#endif

#endif
