// The C interface over OpenColorIO (see shim.h): no exception crosses it.

#include "shim.h"

#include <OpenColorIO/OpenColorIO.h>

#include <cstdlib>
#include <cstring>
#include <exception>
#include <string>

namespace OCIO = OCIO_NAMESPACE;

struct ArclightOcioConfig {
    OCIO::ConstConfigRcPtr config;
};

struct ArclightOcioProcessor {
    OCIO::ConstCPUProcessorRcPtr cpu;
};

static char *dup(const std::string &s) {
    char *out = static_cast<char *>(std::malloc(s.size() + 1));
    if (out) std::memcpy(out, s.c_str(), s.size() + 1);
    return out;
}

static void fail(char **err, const char *what) {
    if (err) *err = dup(what);
}

extern "C" {

void arclight_ocio_free_string(char *s) { std::free(s); }

char *arclight_ocio_version(void) { return dup(OCIO::GetVersion()); }

char *arclight_ocio_resolve(const char *name, char **err) {
    try {
        return dup(OCIO::ResolveConfigPath(name));
    } catch (const std::exception &e) {
        fail(err, e.what());
        return nullptr;
    }
}

char *arclight_ocio_builtins(void) {
    std::string out;
    try {
        const OCIO::BuiltinConfigRegistry &reg = OCIO::BuiltinConfigRegistry::Get();
        for (size_t i = 0; i < reg.getNumBuiltinConfigs(); ++i) {
            out += std::string("ocio://") + reg.getBuiltinConfigName(i) + "\t" + reg.getBuiltinConfigUIName(i) + "\n";
        }
    } catch (const std::exception &) {
    }
    return dup(out);
}

ArclightOcioConfig *arclight_ocio_config_open(const char *name, char **err) {
    try {
        return new ArclightOcioConfig{OCIO::Config::CreateFromFile(name)};
    } catch (const std::exception &e) {
        fail(err, e.what());
        return nullptr;
    }
}

void arclight_ocio_config_free(ArclightOcioConfig *c) { delete c; }

char *arclight_ocio_config_list(const ArclightOcioConfig *c, int what, const char *display) {
    std::string out;
    try {
        const OCIO::Config &cfg = *c->config;
        switch (what) {
        case 0:
            for (int i = 0; i < cfg.getNumColorSpaces(); ++i) out += std::string(cfg.getColorSpaceNameByIndex(i)) + "\n";
            break;
        case 1:
            for (int i = 0; i < cfg.getNumDisplays(); ++i) out += std::string(cfg.getDisplay(i)) + "\n";
            break;
        case 2:
            for (int i = 0; i < cfg.getNumViews(display ? display : ""); ++i) out += std::string(cfg.getView(display, i)) + "\n";
            break;
        case 3:
            for (int i = 0; i < cfg.getNumRoles(); ++i) {
                const char *role = cfg.getRoleName(i);
                const OCIO::ConstColorSpaceRcPtr cs = cfg.getColorSpace(role);
                if (cs) out += std::string(role) + "\t" + cs->getName() + "\n";
            }
            break;
        }
    } catch (const std::exception &) {
    }
    return dup(out);
}

char *arclight_ocio_config_default_view(const ArclightOcioConfig *c, const char *display) {
    try {
        return dup(display ? c->config->getDefaultView(display) : c->config->getDefaultDisplay());
    } catch (const std::exception &) {
        return dup("");
    }
}

ArclightOcioProcessor *arclight_ocio_processor(const ArclightOcioConfig *c, const char *src, const char *dst, char **err) {
    try {
        return new ArclightOcioProcessor{c->config->getProcessor(src, dst)->getDefaultCPUProcessor()};
    } catch (const std::exception &e) {
        fail(err, e.what());
        return nullptr;
    }
}

ArclightOcioProcessor *arclight_ocio_view_processor(const ArclightOcioConfig *c, const char *src, const char *display, const char *view, char **err) {
    try {
        OCIO::DisplayViewTransformRcPtr t = OCIO::DisplayViewTransform::Create();
        t->setSrc(src);
        t->setDisplay(display);
        t->setView(view);
        return new ArclightOcioProcessor{c->config->getProcessor(t)->getDefaultCPUProcessor()};
    } catch (const std::exception &e) {
        fail(err, e.what());
        return nullptr;
    }
}

void arclight_ocio_processor_free(ArclightOcioProcessor *p) { delete p; }

int arclight_ocio_apply(const ArclightOcioProcessor *p, float *rgba, size_t n, char **err) {
    try {
        OCIO::PackedImageDesc img(rgba, static_cast<long>(n), 1, 4);
        p->cpu->apply(img);
        return 0;
    } catch (const std::exception &e) {
        fail(err, e.what());
        return 1;
    }
}

}  // extern "C"
