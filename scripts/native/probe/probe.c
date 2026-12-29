/* Calls the native libraries of the port in one process. Prints one line for each request:

     grammar SYMBOL WASM QUERY SOURCE   parses SOURCE and runs QUERY
     fetch URL ROOTS                    GET with the PEM file ROOTS as the only roots, or `-` for none */
#define _GNU_SOURCE
#include <curl/curl.h>
#include <gnu/libc-version.h>
#include <openssl/crypto.h>
#include <openssl/evp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <tree_sitter/api.h>
#include <wasmtime.h>

static char *arguments[256];
static int count;

void probe_argument(const char *text) {
  if (count == 256 || !(arguments[count++] = strdup(text))) abort();
}

static char *contents(const char *path, size_t *size) {
  FILE *file = fopen(path, "rb");
  if (!file || fseek(file, 0, SEEK_END)) { perror(path); exit(1); }
  *size = (size_t)ftell(file);
  rewind(file);
  char *bytes = malloc(*size + 1);
  if (!bytes || fread(bytes, 1, *size, file) != *size) { perror(path); exit(1); }
  fclose(file);
  bytes[*size] = 0;
  return bytes;
}

static void print_digest(const char *text) {
  unsigned char digest[32];
  size_t size = 0;
  if (!EVP_Q_digest(NULL, "SHA256", NULL, text, strlen(text), digest, &size) || size != 32) abort();
  for (size_t i = 0; i < size; i++) printf("%02x", digest[i]);
}

static int failed(const char *what, TSWasmError *error) {
  printf("%s failed: %s\n", what, error->message ? error->message : "no message");
  return 1;
}

static int grammar(wasm_engine_t *engine, char **a) {
  size_t wasm_size, query_size, source_size;
  char *wasm = contents(a[1], &wasm_size), *text = contents(a[2], &query_size), *source = contents(a[3], &source_size);
  TSWasmError error = {0};
  TSWasmStore *store = ts_wasm_store_new(engine, &error);
  if (!store) return failed("store", &error);
  const TSLanguage *language = ts_wasm_store_load_language(store, a[0], wasm, (uint32_t)wasm_size, &error);
  if (!language) return failed(a[0], &error);
  TSParser *parser = ts_parser_new();
  ts_parser_set_wasm_store(parser, store);
  if (!ts_parser_set_language(parser, language)) return failed("language", &error);
  TSTree *tree = ts_parser_parse_string(parser, NULL, source, (uint32_t)source_size);
  if (!tree) return failed("parse", &error);
  TSNode root = ts_tree_root_node(tree);
  uint32_t offset, matches = 0;
  TSQueryError wrong;
  TSQuery *query = ts_query_new(language, text, (uint32_t)query_size, &offset, &wrong);
  if (!query) { printf("query failed: %d at %u\n", wrong, offset); return 1; }
  TSQueryCursor *cursor = ts_query_cursor_new();
  TSQueryMatch match;
  ts_query_cursor_exec(cursor, query, root);
  while (ts_query_cursor_next_match(cursor, &match)) matches++;
  char *shape = ts_node_string(root);
  printf("grammar %s %s, %u matches, ", a[0], ts_node_has_error(root) ? "with errors" : "clean", matches);
  print_digest(shape);
  puts("");
  free(shape);
  ts_query_cursor_delete(cursor);
  ts_query_delete(query);
  ts_tree_delete(tree);
  ts_language_delete(language);
  ts_parser_delete(parser);
  free(wasm);
  free(text);
  free(source);
  return 0;
}

static size_t receive(char *bytes, size_t size, size_t items, void *total) {
  (void)bytes;
  *(size_t *)total += size * items;
  return size * items;
}

static int fetch(char **a) {
  size_t size = 0, total = 0;
  long status = 0, verified = -1;
  CURL *curl = curl_easy_init();
  if (!curl) return 1;
  curl_easy_setopt(curl, CURLOPT_URL, a[0]);
  curl_easy_setopt(curl, CURLOPT_PROXY, "");
  curl_easy_setopt(curl, CURLOPT_NOSIGNAL, 1L);
  curl_easy_setopt(curl, CURLOPT_TIMEOUT_MS, 20000L);
  curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, receive);
  curl_easy_setopt(curl, CURLOPT_WRITEDATA, &total);
  if (strcmp(a[1], "-")) {
    char *pem = contents(a[1], &size);
    struct curl_blob roots = {pem, size, CURL_BLOB_COPY};
    if (curl_easy_setopt(curl, CURLOPT_CAINFO_BLOB, &roots)) return 1;
    free(pem);
  }
  CURLcode code = curl_easy_perform(curl);
  curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &status);
  curl_easy_getinfo(curl, CURLINFO_SSL_VERIFYRESULT, &verified);
  if (code) printf("fetch refused %d: %s\n", (int)code, curl_easy_strerror(code));
  else printf("fetch %ld, %zu bytes, verified %ld\n", status, total, verified);
  curl_easy_cleanup(curl);
  return 0;
}

int probe_run(void) {
  if (curl_global_init(CURL_GLOBAL_DEFAULT)) return 1;
  /* With _GNU_SOURCE, the headers of a newer glibc give strtoul a version that 2.35 lacks. */
  unsigned long major = strtoul(OpenSSL_version(OPENSSL_VERSION_STRING), NULL, 10);
  printf("glibc %s, %s, OpenSSL %lu\n", gnu_get_libc_version(), curl_version(), major);
  /* One engine for all, which stays alive beside TLS. */
  wasm_engine_t *engine = wasm_engine_new();
  int status = 0;
  for (int i = 0; i < count && !status;) {
    if (!strcmp(arguments[i], "grammar") && i + 4 < count) status = grammar(engine, arguments + i + 1), i += 5;
    else if (!strcmp(arguments[i], "fetch") && i + 2 < count) status = fetch(arguments + i + 1), i += 3;
    else status = 2;
  }
  wasm_engine_delete(engine);
  curl_global_cleanup();
  return fflush(stdout) ? 1 : status;
}
