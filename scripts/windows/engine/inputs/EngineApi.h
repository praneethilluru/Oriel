#ifndef ORIEL_ENGINE_API_H_
#define ORIEL_ENGINE_API_H_

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32) && (defined(_M_IX86) || defined(_M_X64) || defined(__i386__) || defined(__x86_64__))
#define ORIEL_CALL __cdecl
#else
#define ORIEL_CALL
#endif

#if defined(__cplusplus)
#define ORIEL_STATIC_ASSERT(condition, message) static_assert(condition, message)
#else
#define ORIEL_STATIC_ASSERT(condition, message) _Static_assert(condition, message)
#endif

#define ORIEL_ENGINE_API_VERSION 2
#define ORIEL_ENGINE_API_MIN_VERSION 1
#define ORIEL_ENGINE_API_V1_SIZE 40
#define ORIEL_APP_ABI_VERSION 2

#define ORIEL_ENGINE_OK 0
#define ORIEL_ENGINE_ERROR_UNSUPPORTED 1
#define ORIEL_ENGINE_ERROR_BAD_ARGUMENT 2
#define ORIEL_ENGINE_ERROR_WRONG_THREAD 3
#define ORIEL_ENGINE_ERROR_STOPPING 4

#define ORIEL_ENGINE_FD_READABLE 0x1u
#define ORIEL_ENGINE_FD_WRITABLE 0x2u

#define ORIEL_ENGINE_SURFACE_NONE 0u
#define ORIEL_ENGINE_SURFACE_WIN32 1u
#define ORIEL_ENGINE_SURFACE_X11 2u
#define ORIEL_ENGINE_SURFACE_WAYLAND 3u

#define ORIEL_ENGINE_WINDOW_SURFACE_V1_SIZE 32u

#define ORIEL_APP_START_OK 0

#define ORIEL_APP_ABI_VERSION_SYMBOL "OrielAppAbiVersion"
#define ORIEL_APP_START_SYMBOL "OrielAppStart"
#define ORIEL_APP_PRE_TRANSLATE_MESSAGE_SYMBOL "OrielAppPreTranslateMessage"
#define ORIEL_APP_STOP_SYMBOL "OrielAppStop"
#define ORIEL_APP_START_FAILURE_SYMBOL "OrielAppStartFailure"
#define ORIEL_APP_START_FAILURE_TEXT_SYMBOL "OrielAppStartFailureText"


#if defined(_WIN32)
#define ORIEL_APP_LIBRARY_NAME "OrielApp.dll"
#else
#define ORIEL_APP_LIBRARY_NAME "liboriel_app.so"
#endif

typedef void (ORIEL_CALL *OrielEngineReply)(void *context, const char *json);
typedef void (ORIEL_CALL *OrielEngineEventSink)(void *context, const char *topic, const char *json);
typedef void (ORIEL_CALL *OrielEngineTask)(void *context);
typedef void (ORIEL_CALL *OrielEngineFdReady)(void *context, int32_t fd, uint32_t ready);
typedef void (ORIEL_CALL *OrielEngineAsk)(void *context, const char *questionJson, OrielEngineReply answer, void *answerContext);

typedef struct OrielEngineDisplay {
  uint32_t size;
  uint32_t kind;
  const char *name;
  void *nativeDisplay;
} OrielEngineDisplay;

typedef struct OrielEngineWindowSurface {
  uint32_t size;
  uint32_t kind;
  uint64_t windowHandle;
  void *nativeDisplay;
  void *nativeSurface;
  void *nativeShellSurface;
  void *nativeToplevel;
} OrielEngineWindowSurface;

typedef struct OrielEngineApi {
  uint32_t version;
  uint32_t size;
  void (ORIEL_CALL *setEventSink)(OrielEngineEventSink sink, void *context);
  void (ORIEL_CALL *hostCall)(const char *verb, const char *argsJson, uint64_t windowHandle, OrielEngineReply reply, void *context);
  void (ORIEL_CALL *engineCall)(const char *name, const char *profileDir, const char *argsJson, OrielEngineReply reply, void *context);
  const char *(ORIEL_CALL *testGateRefusal)(void);
  int32_t (ORIEL_CALL *postTask)(uint64_t delayMicroseconds, OrielEngineTask task, void *context);
  uint64_t (ORIEL_CALL *watchFd)(int32_t fd, uint32_t interest, OrielEngineFdReady ready, void *context);
  void (ORIEL_CALL *unwatchFd)(uint64_t watch);
  const OrielEngineDisplay *(ORIEL_CALL *display)(void);
  int32_t (ORIEL_CALL *attachWindow)(const OrielEngineWindowSurface *surface);
  void (ORIEL_CALL *detachWindow)(uint64_t windowHandle);
  void (ORIEL_CALL *setQuestionHandler)(OrielEngineAsk ask, void *context);
  void (ORIEL_CALL *setDisplayDispatch)(OrielEngineTask dispatch, void *context);
} OrielEngineApi;

typedef uint32_t (ORIEL_CALL *OrielAppAbiVersionFunction)(void);
typedef int32_t (ORIEL_CALL *OrielAppStartFunction)(const OrielEngineApi *engine);
typedef int32_t (ORIEL_CALL *OrielAppPreTranslateFunction)(const void *message);
typedef void (ORIEL_CALL *OrielAppStopFunction)(void);
typedef const char *(ORIEL_CALL *OrielAppStartFailureTextFunction)(void);
typedef int (ORIEL_CALL *OrielAppRunFunction)(void);
typedef const wchar_t *(ORIEL_CALL *OrielAppStartFailureFunction)(void);

ORIEL_STATIC_ASSERT(offsetof(OrielEngineApi, setEventSink) == 8, "the table starts with two 32-bit words");
ORIEL_STATIC_ASSERT(sizeof(uint64_t) == 8, "64-bit handles are 8 bytes");

#if UINTPTR_MAX == 0xFFFFFFFFFFFFFFFFu
ORIEL_STATIC_ASSERT(offsetof(OrielEngineApi, postTask) == ORIEL_ENGINE_API_V1_SIZE, "the v1 table is 40 bytes");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineApi, setDisplayDispatch) == 96, "setDisplayDispatch is the last v2 field");
ORIEL_STATIC_ASSERT(sizeof(OrielEngineApi) == 104, "the v2 table is 104 bytes");
ORIEL_STATIC_ASSERT(sizeof(OrielEngineDisplay) == 24, "OrielEngineDisplay is 24 bytes");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineDisplay, nativeDisplay) == 16, "nativeDisplay follows name");
ORIEL_STATIC_ASSERT(sizeof(OrielEngineWindowSurface) == 48, "OrielEngineWindowSurface is 48 bytes");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineWindowSurface, windowHandle) == 8, "windowHandle follows kind");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineWindowSurface, nativeSurface) == 24, "nativeSurface follows nativeDisplay");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineWindowSurface, nativeShellSurface) == ORIEL_ENGINE_WINDOW_SURFACE_V1_SIZE, "the shell surface follows the v1 fields");
ORIEL_STATIC_ASSERT(offsetof(OrielEngineWindowSurface, nativeToplevel) == 40, "nativeToplevel is the last field");
#endif

#ifdef __cplusplus
}
#endif

#endif
