/*
 * air_stdlib.c — Bibliothèque Standard AirLang v0.1
 * Alignée avec air_runtime.h : types AirStr (data/len), AirList*, AirMap*.
 * Dépendances système : libc, libm et sockets (ws2_32 sous Windows).
 */

#include "air_runtime.h"
#include <stdarg.h>
#include <ctype.h>
#include <time.h>
#include <errno.h>
#include <sys/stat.h>

#ifdef _WIN32
  #include <winsock2.h>
  #include <ws2tcpip.h>
  #include <windows.h>
  #define AIR_SLEEP(ms) Sleep((DWORD)(ms))
#else
  #include <unistd.h>
  #include <pthread.h>
  #include <sys/time.h>
  #include <sys/socket.h>
  #include <netdb.h>
  #define AIR_SLEEP(ms) usleep((useconds_t)((ms)*1000))
#endif


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : io  (wrappeurs autour des fonctions air_file_* du runtime)
 * ═══════════════════════════════════════════════════════════════════════════ */

/* io.read échoue (catchable avec try/catch) si le fichier est illisible. */
AirStr air_io_read(AirStr path) {
    AirResult r = air_file_read(path);
    if (!r.is_ok) {
        AirStr msg = air_concat(air_str("impossible de lire le fichier : "), path);
        air_fail(msg);
    }
    return *(AirStr*)r.value;
}
bool air_io_write(AirStr path, AirStr content)  { return air_file_write(path, content).is_ok; }
bool air_io_append(AirStr path, AirStr content) { return air_file_append(path, content).is_ok; }
bool      air_io_exists(AirStr path) { return air_file_exists(path); }

bool air_io_delete(AirStr path) {
    return remove(path.data) == 0;
}

bool air_io_mkdir(AirStr path) {
#ifdef _WIN32
    if (CreateDirectoryA(path.data, NULL)) return true;
    if (GetLastError() != ERROR_ALREADY_EXISTS) return false;
    DWORD attributes = GetFileAttributesA(path.data);
    return attributes != INVALID_FILE_ATTRIBUTES && (attributes & FILE_ATTRIBUTE_DIRECTORY);
#else
    if (mkdir(path.data, 0755) == 0) return true;
    if (errno != EEXIST) return false;
    struct stat info;
    return stat(path.data, &info) == 0 && S_ISDIR(info.st_mode);
#endif
}

AirStr air_io_getenv(AirStr name) {
    const char* value = getenv(name.data);
    return value ? air_str(value) : air_str("");
}

AirList* air_io_lines(AirStr path) {
    AirResult r = air_file_read(path);
    if (!r.is_ok) return air_list_new(sizeof(AirStr));
    AirStr content = *(AirStr*)r.value;
    return air_str_split(content, air_str("\n"));
}

void air_io_print(AirStr s)   { fwrite(s.data, 1, s.len, stdout); }
void air_io_println(AirStr s) { fwrite(s.data, 1, s.len, stdout); putchar('\n'); }
AirStr air_io_input(AirStr prompt) { return air_input(prompt); }


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : string  (wrappeurs + fonctions supplémentaires)
 * ═══════════════════════════════════════════════════════════════════════════ */

AirList* air_string_split(AirStr s, AirStr sep)          { return air_str_split(s, sep); }
AirStr   air_string_trim(AirStr s)                       { return air_str_trim(s); }
AirStr   air_string_upper(AirStr s)                      { return air_str_upper(s); }
AirStr   air_string_lower(AirStr s)                      { return air_str_lower(s); }
bool     air_string_contains(AirStr s, AirStr sub)       { return air_str_contains(s, sub); }
AirStr   air_string_replace(AirStr s, AirStr o, AirStr n){ return air_str_replace(s, o, n); }
int64_t  air_string_length(AirStr s)                     { return air_str_length(s); }

AirStr air_string_join(AirList* parts, AirStr sep) {
    return air_list_join(parts, sep);
}

AirStr air_string_trim_left(AirStr s) {
    size_t start = 0;
    while (start < s.len && isspace((unsigned char)s.data[start])) start++;
    return air_str_n(s.data + start, s.len - start);
}

AirStr air_string_trim_right(AirStr s) {
    size_t end = s.len;
    while (end > 0 && isspace((unsigned char)s.data[end-1])) end--;
    return air_str_n(s.data, end);
}

bool air_string_starts_with(AirStr s, AirStr prefix) {
    if (prefix.len > s.len) return false;
    return memcmp(s.data, prefix.data, prefix.len) == 0;
}

bool air_string_ends_with(AirStr s, AirStr suffix) {
    if (suffix.len > s.len) return false;
    return memcmp(s.data + s.len - suffix.len, suffix.data, suffix.len) == 0;
}

int64_t air_string_index_of(AirStr s, AirStr sub) {
    if (sub.len == 0) return 0;
    if (sub.len > s.len) return -1;
    for (size_t i = 0; i <= s.len - sub.len; i++) {
        if (memcmp(s.data + i, sub.data, sub.len) == 0)
            return (int64_t)i;
    }
    return -1;
}

AirStr air_string_repeat(AirStr s, int64_t n) {
    if (n <= 0 || s.len == 0) return air_str("");
    size_t total = s.len * (size_t)n;
    char* buf = (char*)air_alloc_atomic(total + 1);
    for (int64_t i = 0; i < n; i++) memcpy(buf + i * s.len, s.data, s.len);
    buf[total] = '\0';
    AirStr result = air_str_n(buf, total);
    air_free(buf);
    return result;
}

AirStr air_string_reverse(AirStr s) {
    char* buf = (char*)air_alloc_atomic(s.len + 1);
    for (size_t i = 0; i < s.len; i++) buf[i] = s.data[s.len - 1 - i];
    buf[s.len] = '\0';
    AirStr result = air_str_n(buf, s.len);
    air_free(buf);
    return result;
}

AirStr air_string_slice(AirStr s, int64_t start, int64_t end_idx) {
    if (start < 0) start = 0;
    if (end_idx < 0 || (size_t)end_idx > s.len) end_idx = (int64_t)s.len;
    if (start >= end_idx) return air_str("");
    return air_str_n(s.data + start, (size_t)(end_idx - start));
}

int64_t air_string_to_int(AirStr s)   { return (int64_t)strtoll(s.data, NULL, 10); }
double  air_string_to_float(AirStr s) { return strtod(s.data, NULL); }


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : list  (wrappeurs autour des fonctions air_list_* du runtime)
 * ═══════════════════════════════════════════════════════════════════════════ */

/* Les éléments sont stockés par valeur (elem_size octets). Ces fonctions ne dépendent donc
 * pas du type : elles travaillent sur des octets. Le typage est fait par le compilateur. */

int64_t air_list_length_stdlib(AirList* l) { return air_list_length(l); }

/* Pointeur vers l'élément i (vérifie les bornes). */
void* air_list_get_stdlib(AirList* l, int64_t i) { return air_list_at(l, i); }

void air_list_set_stdlib(AirList* l, int64_t i, const void* v) {
    memcpy(air_list_at(l, i), v, l->elem_size);
}

void air_list_append_stdlib(AirList* l, const void* v) { air_list_push(l, v); }

void air_list_prepend_stdlib(AirList* l, const void* item) {
    air_list_push(l, item);                       /* agrandit la liste */
    size_t es = l->elem_size;
    memmove(l->data + es, l->data, (l->len - 1) * es);
    memcpy(l->data, item, es);
}

/* Retire le dernier élément et le copie dans *out (erreur d'exécution si la liste est vide). */
void air_list_pop_stdlib(AirList* l, void* out) { air_list_pop_into(l, out); }

AirList* air_list_reverse_stdlib(AirList* l) { return air_list_reversed(l); }

AirList* air_list_slice_stdlib(AirList* l, int64_t start, int64_t end_idx) {
    AirList* result = air_list_new(l->elem_size);
    if (start < 0) start = 0;
    if (end_idx < 0 || (size_t)end_idx > l->len) end_idx = (int64_t)l->len;
    for (int64_t i = start; i < end_idx; i++) air_list_push(result, l->data + (size_t)i * l->elem_size);
    return result;
}

AirList* air_list_concat_stdlib(AirList* a, AirList* b) {
    if (a->elem_size != b->elem_size) air_runtime_error("list.concat : les deux listes n'ont pas le même type d'éléments");
    AirList* result = air_list_new(a->elem_size);
    for (size_t i = 0; i < a->len; i++) air_list_push(result, a->data + i * a->elem_size);
    for (size_t i = 0; i < b->len; i++) air_list_push(result, b->data + i * b->elem_size);
    return result;
}


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : math  (wrappeurs autour des fonctions air_* du runtime)
 * ═══════════════════════════════════════════════════════════════════════════ */

double  air_math_abs(double x)            { return x < 0 ? -x : x; }
double  air_math_pow(double b, double e)  { return air_pow(b, e);   }
double  air_math_sqrt(double x)           { return air_sqrt(x);     }
double  air_math_floor(double x)          { return (double)air_floor(x); }
double  air_math_ceil(double x)           { return (double)air_ceil(x);  }
double  air_math_round(double x)          { return (double)air_round(x); }
double  air_math_min(double a, double b)  { return a < b ? a : b;   }
double  air_math_max(double a, double b)  { return a > b ? a : b;   }
double  air_math_random(void)             { return air_random();     }

double air_math_clamp(double v, double lo, double hi) {
    if (v < lo) return lo;
    if (v > hi) return hi;
    return v;
}

int64_t air_math_random_int(int64_t lo, int64_t hi) {
    if (lo > hi) { int64_t t = lo; lo = hi; hi = t; }
    return lo + (int64_t)(air_random() * (double)(hi - lo + 1));
}

double air_math_log(double x)  { return log(x);   }
double air_math_log2(double x) { return log2(x);  }
double air_math_log10(double x){ return log10(x); }
double air_math_sin(double x)  { return sin(x);   }
double air_math_cos(double x)  { return cos(x);   }
double air_math_tan(double x)  { return tan(x);   }
double air_math_atan2(double y, double x) { return atan2(y, x); }


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : time
 * ═══════════════════════════════════════════════════════════════════════════ */

int64_t air_time_now(void)  { return (int64_t)time(NULL); }

int64_t air_time_now_ms(void) {
#ifdef _WIN32
    FILETIME ft;
    ULARGE_INTEGER u;
    GetSystemTimeAsFileTime(&ft);
    u.LowPart = ft.dwLowDateTime;
    u.HighPart = ft.dwHighDateTime;
    return (int64_t)((u.QuadPart - 116444736000000000ULL) / 10000ULL);
#else
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t)ts.tv_sec * 1000 + (int64_t)ts.tv_nsec / 1000000;
#endif
}

double air_time_monotonic(void) {
#ifdef _WIN32
    LARGE_INTEGER f, c;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&c);
    return (double)c.QuadPart / (double)f.QuadPart;
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + (double)ts.tv_nsec / 1e9;
#endif
}

void    air_time_sleep(int64_t ms) { AIR_SLEEP(ms); }
void    air_time_sleep_s(double seconds) {
    if (seconds <= 0) return;
    AIR_SLEEP(seconds * 1000.0);
}

AirStr air_time_format(int64_t ts) {
    time_t t = (time_t)ts;
    struct tm* ti = localtime(&t);
    char buf[32];
    strftime(buf, sizeof(buf), "%Y-%m-%d %H:%M:%S", ti);
    return air_str(buf);
}


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : os
 * ═══════════════════════════════════════════════════════════════════════════ */

static int    _air_argc = 0;
static char** _air_argv = NULL;

void air_os_init(int argc, char** argv) { _air_argc = argc; _air_argv = argv; }

AirList* air_os_args(void) {
    AirList* lst = air_list_new(sizeof(AirStr));
    for (int i = 0; i < _air_argc; i++) {
        AirStr s = air_str(_air_argv[i]);
        air_list_push(lst, &s);
    }
    return lst;
}

AirStr air_os_env(AirStr name) {
    const char* val = getenv(name.data);
    return val ? air_str(val) : air_str("");
}

void air_os_exit(int64_t code) { exit((int)code); }

AirStr air_os_cwd(void) {
    char buf[4096];
#ifdef _WIN32
    GetCurrentDirectoryA(sizeof(buf), buf);
#else
    if (!getcwd(buf, sizeof(buf))) buf[0] = '\0';
#endif
    return air_str(buf);
}


/* ═══════════════════════════════════════════════════════════════════════════
 * MODULE : json  (stringify basique)
 * ═══════════════════════════════════════════════════════════════════════════ */

AirStr air_json_stringify_string(AirStr s) {
    char* buf = (char*)air_alloc_atomic(s.len * 2 + 4);
    char* out = buf;
    *out++ = '"';
    for (size_t i = 0; i < s.len; i++) {
        unsigned char c = (unsigned char)s.data[i];
        switch (c) {
            case '"':  *out++ = '\\'; *out++ = '"';  break;
            case '\\': *out++ = '\\'; *out++ = '\\'; break;
            case '\n': *out++ = '\\'; *out++ = 'n';  break;
            case '\r': *out++ = '\\'; *out++ = 'r';  break;
            case '\t': *out++ = '\\'; *out++ = 't';  break;
            default:
                if (c < 0x20) { out += sprintf(out, "\\u%04x", c); }
                else *out++ = (char)c;
        }
    }
    *out++ = '"'; *out = '\0';
    AirStr result = air_str_n(buf, (size_t)(out - buf));
    air_free(buf);
    return result;
}

AirStr air_json_int_to_string(int64_t n) {
    char buf[32];
    snprintf(buf, sizeof(buf), "%lld", (long long)n);
    return air_str(buf);
}

AirStr air_json_float_to_string(double f) {
    char buf[64];
    snprintf(buf, sizeof(buf), "%g", f);
    return air_str(buf);
}

#ifdef _WIN32
typedef SOCKET AirNetSocket;
#define AIR_NET_INVALID_SOCKET INVALID_SOCKET
#else
typedef int AirNetSocket;
#define AIR_NET_INVALID_SOCKET (-1)
#endif

static void air_net_fail_message(const char* message) {
    air_fail(air_str(message));
}

static int air_net_last_error(void) {
#ifdef _WIN32
    return WSAGetLastError();
#else
    return errno;
#endif
}

static void air_net_fail_system_code(const char* operation, int error) {
    char buffer[256];
#ifdef _WIN32
    snprintf(buffer, sizeof(buffer), "%s (code Windows %d)", operation, error);
#else
    snprintf(buffer, sizeof(buffer), "%s : %s", operation, strerror(error));
#endif
    air_net_fail_message(buffer);
}

static void air_net_fail_system(const char* operation) {
    air_net_fail_system_code(operation, air_net_last_error());
}

static void air_net_initialize(void) {
#ifdef _WIN32
    static bool initialized = false;
    if (!initialized) {
        WSADATA data;
        if (WSAStartup(2, 2, &data) != 0) {
            air_net_fail_message("impossible d'initialiser Winsock");
        }
        initialized = true;
    }
#endif
}

static void air_net_close_handle(AirNetSocket socket) {
    if (socket == AIR_NET_INVALID_SOCKET) return;
#ifdef _WIN32
    closesocket(socket);
#else
    close(socket);
#endif
}

static int air_net_set_timeouts(AirNetSocket socket) {
#ifdef _WIN32
    DWORD timeout = 30000;
    if (setsockopt(socket, SOL_SOCKET, SO_RCVTIMEO, (const char*)&timeout, sizeof(timeout)) != 0) return -1;
    if (setsockopt(socket, SOL_SOCKET, SO_SNDTIMEO, (const char*)&timeout, sizeof(timeout)) != 0) return -1;
#else
    struct timeval timeout = {30, 0};
    if (setsockopt(socket, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout)) != 0) return -1;
    if (setsockopt(socket, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout)) != 0) return -1;
#endif
    return 0;
}

static AirNetSocket air_net_connect_c(const char* host, const char* port) {
    air_net_initialize();
    struct addrinfo hints;
    memset(&hints, 0, sizeof(hints));
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM;
    struct addrinfo* addresses = NULL;
    int status = getaddrinfo(host, port, &hints, &addresses);
    if (status != 0) {
        char buffer[256];
        snprintf(buffer, sizeof(buffer), "résolution DNS impossible pour %s : %s", host, gai_strerror(status));
        air_net_fail_message(buffer);
    }
    AirNetSocket connected = AIR_NET_INVALID_SOCKET;
    int last_error = 0;
    for (struct addrinfo* current = addresses; current; current = current->ai_next) {
        AirNetSocket candidate = socket(current->ai_family, current->ai_socktype, current->ai_protocol);
        if (candidate == AIR_NET_INVALID_SOCKET) {
            last_error = air_net_last_error();
            continue;
        }
        if (connect(candidate, current->ai_addr, current->ai_addrlen) == 0 &&
            air_net_set_timeouts(candidate) == 0) {
            connected = candidate;
            break;
        }
        last_error = air_net_last_error();
        air_net_close_handle(candidate);
    }
    freeaddrinfo(addresses);
    if (connected == AIR_NET_INVALID_SOCKET) {
        if (last_error) {
            air_net_fail_system_code("connexion TCP impossible", last_error);
        }
        air_net_fail_message("connexion TCP impossible : aucune adresse accessible");
    }
    return connected;
}

static int64_t air_net_send_raw(AirNetSocket socket, const char* data, size_t length) {
    size_t sent_total = 0;
    while (sent_total < length) {
        size_t remaining = length - sent_total;
        int chunk = remaining > 1024 * 1024 ? 1024 * 1024 : (int)remaining;
        int flags = 0;
#ifdef MSG_NOSIGNAL
        flags = MSG_NOSIGNAL;
#endif
        int sent = send(socket, data + sent_total, chunk, flags);
        if (sent <= 0) return -1;
        sent_total += (size_t)sent;
    }
    return (int64_t)sent_total;
}

static int air_net_recv_raw(AirNetSocket socket, char* data, size_t capacity) {
    return recv(socket, data, (int)capacity, 0);
}

int64_t air_net_connect(AirStr host, AirStr port) {
    if (host.len == 0 || host.len >= 256 || port.len == 0 || port.len >= 32) {
        air_net_fail_message("hôte ou port TCP invalide");
    }
    char host_buffer[256];
    char port_buffer[32];
    memcpy(host_buffer, host.data, host.len);
    host_buffer[host.len] = '\0';
    memcpy(port_buffer, port.data, port.len);
    port_buffer[port.len] = '\0';
    return (int64_t)air_net_connect_c(host_buffer, port_buffer);
}

int64_t air_net_connect_int(AirStr host, int64_t port) {
    char buffer[32];
    snprintf(buffer, sizeof(buffer), "%lld", (long long)port);
    return air_net_connect(host, air_str(buffer));
}

int64_t air_net_send(int64_t socket_value, AirStr data) {
    AirNetSocket socket = (AirNetSocket)socket_value;
    if (socket == AIR_NET_INVALID_SOCKET) {
        air_net_fail_message("descripteur TCP invalide");
    }
    int64_t result = air_net_send_raw(socket, data.data, data.len);
    if (result < 0) air_net_fail_system("envoi TCP impossible");
    return result;
}

AirStr air_net_recv(int64_t socket_value, int64_t max_bytes) {
    if (max_bytes <= 0) return air_str("");
    size_t capacity = (size_t)max_bytes;
    if (capacity > 16u * 1024u * 1024u) capacity = 16u * 1024u * 1024u;
    AirNetSocket socket = (AirNetSocket)socket_value;
    if (socket == AIR_NET_INVALID_SOCKET) {
        air_net_fail_message("descripteur TCP invalide");
    }
    char* buffer = (char*)malloc(capacity);
    if (!buffer) air_net_fail_message("mémoire insuffisante pour recv");
    int count = air_net_recv_raw(socket, buffer, capacity);
    if (count < 0) {
        int error = air_net_last_error();
        free(buffer);
        air_net_fail_system_code("réception TCP impossible", error);
    }
    AirStr result = air_str_n(buffer, (size_t)count);
    free(buffer);
    return result;
}

void air_net_close(int64_t socket_value) {
    air_net_close_handle((AirNetSocket)socket_value);
}

static void air_http_parse_url(
    AirStr url,
    char* host,
    size_t host_capacity,
    char* port,
    size_t port_capacity,
    char* path,
    size_t path_capacity
) {
    if (url.len >= 8 && memcmp(url.data, "https://", 8) == 0) {
        air_net_fail_message("HTTPS nécessite un client TLS ; cette base supporte HTTP/1.0 uniquement");
    }
    if (url.len <= 7 || memcmp(url.data, "http://", 7) != 0) {
        air_net_fail_message("URL HTTP attendue : http://hôte[:port]/chemin");
    }
    for (size_t index = 0; index < url.len; index++) {
        unsigned char character = (unsigned char)url.data[index];
        if (character <= 0x20 || character == 0x7f) {
            air_net_fail_message("URL HTTP contenant un espace ou un caractère de contrôle");
        }
    }
    const char* authority = url.data + 7;
    const char* end = url.data + url.len;
    const char* slash = (const char*)memchr(authority, '/', (size_t)(end - authority));
    const char* authority_end = slash ? slash : end;
    if (authority_end == authority) air_net_fail_message("hôte absent de l'URL HTTP");
    const char* colon = (const char*)memchr(authority, ':', (size_t)(authority_end - authority));
    size_t host_length = colon ? (size_t)(colon - authority) : (size_t)(authority_end - authority);
    size_t port_length = colon ? (size_t)(authority_end - colon - 1) : 2;
    if (host_length == 0 || host_length >= host_capacity || port_length == 0 || port_length >= port_capacity) {
        air_net_fail_message("hôte ou port HTTP trop long");
    }
    memcpy(host, authority, host_length);
    host[host_length] = '\0';
    if (colon) {
        memcpy(port, colon + 1, port_length);
    } else {
        memcpy(port, "80", 2);
    }
    port[port_length] = '\0';
    if (slash) {
        size_t path_length = (size_t)(end - slash);
        if (path_length >= path_capacity) air_net_fail_message("chemin HTTP trop long");
        memcpy(path, slash, path_length);
        path[path_length] = '\0';
    } else {
        if (path_capacity < 2) air_net_fail_message("tampon de chemin HTTP trop petit");
        memcpy(path, "/", 2);
    }
}

AirStr air_http_get(AirStr url) {
    char host[256];
    char port[32];
    char path[2048];
    air_http_parse_url(url, host, sizeof(host), port, sizeof(port), path, sizeof(path));
    AirNetSocket socket = air_net_connect_c(host, port);
    const char* format = "GET %s HTTP/1.0\r\nHost: %s:%s\r\nConnection: close\r\n\r\n";
    int request_length = snprintf(NULL, 0, format, path, host, port);
    if (request_length < 0) {
        air_net_close_handle(socket);
        air_net_fail_message("impossible de construire la requête HTTP");
    }
    char* request = (char*)malloc((size_t)request_length + 1);
    if (!request) {
        air_net_close_handle(socket);
        air_net_fail_message("mémoire insuffisante pour la requête HTTP");
    }
    snprintf(request, (size_t)request_length + 1, format, path, host, port);
    if (air_net_send_raw(socket, request, (size_t)request_length) < 0) {
        int error = air_net_last_error();
        free(request);
        air_net_close_handle(socket);
        air_net_fail_system_code("envoi de la requête HTTP impossible", error);
    }
    free(request);
    size_t capacity = 8192;
    size_t length = 0;
    char* response = (char*)malloc(capacity + 1);
    if (!response) {
        air_net_close_handle(socket);
        air_net_fail_message("mémoire insuffisante pour la réponse HTTP");
    }
    for (;;) {
        if (length == capacity) {
            if (capacity >= 16u * 1024u * 1024u) {
                free(response);
                air_net_close_handle(socket);
                air_net_fail_message("réponse HTTP supérieure à 16 Mio");
            }
            capacity *= 2;
            char* larger = (char*)realloc(response, capacity + 1);
            if (!larger) {
                free(response);
                air_net_close_handle(socket);
                air_net_fail_message("mémoire insuffisante pour la réponse HTTP");
            }
            response = larger;
        }
        int count = air_net_recv_raw(socket, response + length, capacity - length);
        if (count < 0) {
            int error = air_net_last_error();
            free(response);
            air_net_close_handle(socket);
            air_net_fail_system_code("réception de la réponse HTTP impossible", error);
        }
        if (count == 0) break;
        length += (size_t)count;
    }
    air_net_close_handle(socket);
    response[length] = '\0';
    AirStr result = air_str_n(response, length);
    free(response);
    return result;
}

int64_t air_http_status(AirStr response) {
    if (response.len < 12 || memcmp(response.data, "HTTP/", 5) != 0) return 0;
    int status = 0;
    for (size_t index = 9; index < 12; index++) {
        if (response.data[index] < '0' || response.data[index] > '9') return 0;
        status = status * 10 + (response.data[index] - '0');
    }
    return status;
}

AirStr air_http_body(AirStr response) {
    for (size_t index = 0; index + 3 < response.len; index++) {
        if (response.data[index] == '\r' && response.data[index + 1] == '\n' &&
            response.data[index + 2] == '\r' && response.data[index + 3] == '\n') {
            size_t start = index + 4;
            return air_str_n(response.data + start, response.len - start);
        }
    }
    return air_str("");
}

typedef struct {
    AirFn function;
    int64_t argument;
    int64_t result;
} AirThreadTask;

#ifdef _WIN32
typedef struct {
    HANDLE handle;
    AirThreadTask* task;
} AirThreadHandle;

static DWORD WINAPI air_thread_windows_main(LPVOID pointer) {
    AirThreadTask* task = (AirThreadTask*)pointer;
    int64_t (*function)(void*, int64_t) = (int64_t (*)(void*, int64_t))task->function.fn;
    task->result = function(task->function.env, task->argument);
    return 0;
}
#else
typedef struct {
    pthread_t handle;
    AirThreadTask* task;
} AirThreadHandle;

static void* air_thread_posix_main(void* pointer) {
    AirThreadTask* task = (AirThreadTask*)pointer;
    int64_t (*function)(void*, int64_t) = (int64_t (*)(void*, int64_t))task->function.fn;
    task->result = function(task->function.env, task->argument);
    return NULL;
}
#endif

int64_t air_thread_spawn(AirFn function, int64_t argument) {
    if (!function.fn) {
        air_net_fail_message("fonction de thread absente");
    }
    AirThreadTask* task = (AirThreadTask*)malloc(sizeof(AirThreadTask));
    AirThreadHandle* handle = (AirThreadHandle*)malloc(sizeof(AirThreadHandle));
    if (!task || !handle) {
        free(task);
        free(handle);
        air_net_fail_message("mémoire insuffisante pour créer un thread");
    }
    task->function = function;
    task->argument = argument;
    task->result = 0;
    handle->task = task;
#ifdef _WIN32
    handle->handle = CreateThread(NULL, 0, air_thread_windows_main, task, 0, NULL);
    if (!handle->handle) {
        free(task);
        free(handle);
        air_net_fail_system("création du thread Windows impossible");
    }
#else
    int status = pthread_create(&handle->handle, NULL, air_thread_posix_main, task);
    if (status != 0) {
        free(task);
        free(handle);
        air_net_fail_message("création du thread POSIX impossible");
    }
#endif
    return (int64_t)handle;
}

int64_t air_thread_join(int64_t handle_value) {
    AirThreadHandle* handle = (AirThreadHandle*)handle_value;
    if (!handle || !handle->task) {
        air_net_fail_message("descripteur de thread invalide");
    }
#ifdef _WIN32
    if (WaitForSingleObject(handle->handle, INFINITE) != WAIT_OBJECT_0) {
        air_net_fail_system("attente du thread Windows impossible");
    }
    CloseHandle(handle->handle);
#else
    if (pthread_join(handle->handle, NULL) != 0) {
        air_net_fail_message("attente du thread POSIX impossible");
    }
#endif
    int64_t result = handle->task->result;
    free(handle->task);
    free(handle);
    return result;
}
