import { invoke as tauriInvoke } from "@tauri-apps/api/core";

const LOCAL_AUTH_TOKEN = "lumina-local-client";

function toSnakeKey(key: string) {
  return key.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

function toCamelKey(key: string) {
  return key.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

function mapKeys(value: unknown, keyMapper: (key: string) => string): unknown {
  if (Array.isArray(value)) {
    return value.map((item) => mapKeys(item, keyMapper));
  }
  if (!value || typeof value !== "object") {
    return value;
  }
  if (value instanceof Uint8Array || value instanceof ArrayBuffer || value instanceof Blob || value instanceof File) {
    return value;
  }
  return Object.fromEntries(
    Object.entries(value as Record<string, unknown>).map(([key, item]) => [
      keyMapper(key),
      mapKeys(item, keyMapper),
    ])
  );
}

function toRustArgs<T>(value: T): T {
  return mapKeys(value, toSnakeKey) as T;
}

function fromRust<T>(value: T): T {
  return mapKeys(value, toCamelKey) as T;
}

async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const result = await tauriInvoke<T>(command, toRustArgs(args ?? {}));
  return fromRust(result);
}

function routeResponse(result: unknown): Response {
  const maybe = result as ApiResponse<unknown>;
  if (maybe && typeof maybe === "object" && "success" in maybe) {
    const status = maybe.success ? 200 : 400;
    const payload =
      Array.isArray(maybe.data)
        ? { success: maybe.success, data: maybe.data, items: maybe.data, error: maybe.error }
        : maybe.data !== undefined
          ? { success: maybe.success, data: maybe.data, item: maybe.data, error: maybe.error }
          : { success: maybe.success, error: maybe.error };
    return new Response(JSON.stringify(payload), {
      status,
      headers: { "Content-Type": "application/json" },
    });
  }

  return new Response(JSON.stringify(result), {
    status: 200,
    headers: { "Content-Type": "application/json" },
  });
}

// ─── Auth ───

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  email: string;
  password: string;
  name: string;
}

export interface AuthResponse {
  token: string;
  user: {
    id: string;
    email: string;
    name: string;
  };
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
}

let authToken: string | null = null;

export function setAuthToken(token: string | null) {
  authToken = token ?? LOCAL_AUTH_TOKEN;
}

export function getAuthToken(): string | null {
  authToken = LOCAL_AUTH_TOKEN;
  return authToken;
}

export async function login(request: LoginRequest): Promise<ApiResponse<AuthResponse>> {
  const result = await invoke<ApiResponse<AuthResponse>>("login", { request });
  if (result.success && result.data) {
    setAuthToken(result.data.token);
  }
  return result;
}

export async function register(request: RegisterRequest): Promise<ApiResponse<AuthResponse>> {
  const result = await invoke<ApiResponse<AuthResponse>>("register", { request });
  if (result.success && result.data) {
    setAuthToken(result.data.token);
  }
  return result;
}

export async function getCurrentUser(): Promise<ApiResponse<{ id: string; email: string; name: string }>> {
  const token = getAuthToken();
  if (!token) return { success: false, error: "Not authenticated" };
  return invoke("get_current_user", { token });
}

export async function logout(): Promise<void> {
  await invoke("logout");
  setAuthToken(LOCAL_AUTH_TOKEN);
}

// ─── Account ───

export async function getAccount() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_account", { token });
}

export async function updateAccount(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_account", { token, request });
}

// ─── Books ───

export async function listBooks() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_books", { token });
}

export async function getBook(bookId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_book", { token, bookId });
}

export async function createBook(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_book", { token, request });
}

export async function updateBook(bookId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_book", { token, bookId, request });
}

export async function deleteBook(bookId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_book", { token, bookId });
}

export async function uploadBookFile(bookId: string, fileName: string, fileData: Uint8Array) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("upload_book_file", { token, bookId, fileName, fileData: Array.from(fileData) });
}

export async function getBookFile(bookId: string): Promise<Uint8Array> {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  const result = await invoke<ApiResponse<number[]>>("get_book_file", { token, bookId });
  if (!result.success || !result.data) throw new Error(result.error || "Failed to get book file");
  return new Uint8Array(result.data);
}

export async function uploadBookCover(bookId: string, imageData: Uint8Array) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("upload_book_cover", { token, bookId, imageData: Array.from(imageData) });
}

export async function getBookCover(bookId: string): Promise<Uint8Array> {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  const result = await invoke<ApiResponse<number[]>>("get_book_cover", { token, bookId });
  if (!result.success || !result.data) throw new Error(result.error || "Failed to get book cover");
  return new Uint8Array(result.data);
}

export async function updateBookProgress(bookId: string, progress: number) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_book_progress", { token, bookId, progress });
}

export async function getBookProgress(bookId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_book_progress", { token, bookId });
}

// ─── Highlights ───

export async function listHighlights(params?: { bookId?: string; articleId?: string }) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_highlights", { token, bookId: params?.bookId, articleId: params?.articleId });
}

export async function createHighlight(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_highlight", { token, request });
}

export async function updateHighlight(highlightId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_highlight", { token, highlightId, request });
}

export async function deleteHighlight(highlightId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_highlight", { token, highlightId });
}

export async function getHighlightReferences(highlightId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_highlight_references", { token, highlightId });
}

// ─── Viewpoints ───

export async function listViewpoints() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_viewpoints", { token });
}

export async function getViewpoint(viewpointId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_viewpoint", { token, viewpointId });
}

export async function createViewpoint(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_viewpoint", { token, request });
}

export async function updateViewpoint(viewpointId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_viewpoint", { token, viewpointId, request });
}

export async function deleteViewpoint(viewpointId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_viewpoint", { token, viewpointId });
}

export async function getViewpointBlocks(viewpointId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_viewpoint_blocks", { token, viewpointId });
}

export async function updateViewpointBlocks(viewpointId: string, blocks: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_viewpoint_blocks", { token, viewpointId, blocks });
}

// ─── Articles ───

export async function listArticles(params?: { archived?: boolean; favorite?: boolean; reading?: boolean }) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_articles", { token, ...params });
}

export async function getArticle(articleId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_article", { token, articleId });
}

export async function createArticle(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_article", { token, request });
}

export async function importArticleFromUrl(url: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("import_article_from_url", { token, request: { url } });
}

export async function updateArticle(articleId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_article", { token, articleId, request });
}

export async function deleteArticle(articleId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_article", { token, articleId });
}

// ─── Settings ───

export async function listModels() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_models", { token });
}

export async function createModel(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_model", { token, request });
}

export async function updateModel(modelId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_model", { token, modelId, request });
}

export async function deleteModel(modelId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_model", { token, modelId });
}

export async function testModel(modelId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("test_model", { token, modelId });
}

export async function testModelConfig(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("test_model_config", { token, request });
}

export async function getModelBindings() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_model_bindings", { token });
}

export async function setModelBinding(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("set_model_binding", { token, request });
}

export async function getSchedule() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_schedule", { token });
}

export async function setSchedule(schedule: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("set_schedule", { token, schedule });
}

// ─── AI ───

export async function explain(request: { content: string; context?: string }) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("explain", { token, request });
}

export async function aiChat(request: { messages: unknown[]; modelId?: string }) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("chat", { token, request });
}

// ─── Scout ───

export async function listScoutChannels() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_channels", { token });
}

export async function listScoutSources() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_sources", { token });
}

export async function createScoutSource(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_source", { token, request });
}

export async function deleteScoutSource(sourceId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_source", { token, sourceId });
}

export async function listScoutTasks() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_tasks", { token });
}

export async function createScoutTask(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_task", { token, request });
}

export async function deleteScoutTask(taskId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_task", { token, taskId });
}

export async function getScoutConfig() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_config", { token });
}

export async function updateScoutConfig(config: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_config", { token, config });
}

// ─── Preferences ───

export async function getReaderSettings() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_reader_settings", { token });
}

export async function setReaderSettings(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("set_reader_settings", { token, request });
}

export async function getUiPreferences() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_ui_preferences", { token });
}

export async function setUiPreferences(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("set_ui_preferences", { token, request });
}

// ─── Graph ───

export async function getGraphData() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_graph_data", { token });
}

// ─── System ───

export async function getSystemInfo() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_system_info", { token });
}

export async function exportData(exportPath: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("export_data", { token, exportPath });
}

export async function importData(importPath: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("import_data", { token, importPath });
}

// ─── Account ───

export async function deleteAccount() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_account", { token });
}

// ─── Books extended ───

export async function getPdfPageImages(bookId: string, pageNumbers: number[]) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_pdf_page_images", { token, bookId, pageNumbers });
}

export async function rebuildPdfPageImages(bookId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("rebuild_pdf_page_images", { token, bookId });
}

// ─── Articles extended ───

export async function updateArticleProgress(articleId: string, progress: number) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_article_progress", { token, articleId, progress });
}

// ─── Scout extended ───

export async function listScoutEntries(taskId?: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_entries", { token, taskId });
}

export async function listScoutPatches(taskId?: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_patches", { token, taskId });
}

export async function listScoutArticles(archived?: boolean) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_scout_articles", { token, archived });
}

export async function updateScoutSource(sourceId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_source", { token, sourceId, request });
}

export async function runScoutTask(taskId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("run_task", { token, taskId });
}

export async function getScoutJobStatus(taskId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_scout_job_status", { token, taskId });
}

export async function approvePatch(patchId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("approve_patch", { token, patchId });
}

export async function rejectPatch(patchId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("reject_patch", { token, patchId });
}

export async function expandPatch(patchId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("expand_patch", { token, patchId });
}

export async function getScoutCredentials() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_credentials", { token });
}

export async function createScoutCredential(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_credential", { token, request });
}

export async function deleteScoutCredential(credentialId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_credential", { token, credentialId });
}

// ─── Import ───

export async function listImportSources() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_import_sources", { token });
}

export async function createImportSource(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_import_source", { token, request });
}

export async function deleteImportSource(sourceId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_import_source", { token, sourceId });
}

export async function startImport(sourceId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("start_import", { token, sourceId });
}

export async function getImportJobStatus(jobId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_job_status", { token, jobId });
}

// ─── Settings extended ───

export async function getArchiveSettings() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_archive_settings", { token });
}

export async function setArchiveSettings(settings: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("set_archive_settings", { token, settings });
}

// ─── AI extended ───

export async function generateArticle(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("generate_article", { token, request });
}

// ─── Publish ───

export async function listPublishTargets() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_targets", { token });
}

export async function createPublishTarget(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_target", { token, request });
}

export async function updatePublishTarget(targetId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_target", { token, targetId, request });
}

export async function deletePublishTarget(targetId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_target", { token, targetId });
}

export async function listPublishTasks() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_publish_tasks", { token });
}

export async function createPublishTask(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_publish_task", { token, request });
}

export async function updatePublishTask(taskId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_publish_task", { token, taskId, request });
}

export async function deletePublishTask(taskId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_publish_task", { token, taskId });
}

export async function publishNow(taskId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("publish_now", { token, taskId });
}

export async function listPublishRecords() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_records", { token });
}

// ─── Translation ───

function stableHash(value: unknown) {
  const text = JSON.stringify(value);
  let hash = 0x811c9dc5;
  for (let index = 0; index < text.length; index += 1) {
    hash ^= text.charCodeAt(index);
    hash = Math.imul(hash, 0x01000193);
  }
  return (hash >>> 0).toString(16);
}

export async function translateBookSection(bookId: string, sectionIndex: number, targetLanguage: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  const bookResult = (await getBook(bookId)) as ApiResponse<any>;
  const book = bookResult.data;
  const section = book?.content?.[sectionIndex];
  if (!section) {
    throw new Error("章节不存在");
  }
  const sourceHash = stableHash({ content: section.content, blocks: section.blocks });
  const result = (await invoke("translate_book_section", {
    token,
    request: {
      bookId,
      sectionId: section.id,
      sectionIndex,
      pageIndex: section.pageIndex ?? sectionIndex,
      chapterHref: section.href,
      sourceHash,
      targetLanguage,
      content: section.content ?? "",
      modelId: null,
    },
  })) as ApiResponse<any>;
  if (result.success && result.data) {
    result.data = {
      ...result.data,
      userId: book.userId,
      bookId,
      sectionId: section.id,
      sectionIndex,
      pageIndex: section.pageIndex ?? sectionIndex,
      chapterHref: section.href,
      sourceHash,
      targetLanguage,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };
  }
  return result;
}

export async function getTranslation(translationId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_translation", { token, translationId });
}

export async function translateArticle(articleId: string, sectionIndex: number, targetLanguage: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  void sectionIndex;
  const articleResult = (await getArticle(articleId)) as ApiResponse<any>;
  const article = articleResult.data;
  if (!article) {
    throw new Error("文章不存在");
  }
  return invoke("translate_article", {
    token,
    request: {
      articleId,
      sourceHash: stableHash(article.content ?? []),
      targetLanguage,
      content: article.content ?? [],
      modelId: null,
      title: article.title,
    },
  });
}

// ─── Aggregate ───

export async function getAggregateStatus() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_aggregate_status", { token });
}

export async function runAggregate(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("run_aggregate", { token, request });
}

// ─── Annotations ───

export async function listAnnotations(viewpointId?: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_annotations", { token, viewpointId });
}

export async function createAnnotation(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_annotation", { token, request });
}

export async function deleteAnnotation(annotationId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("delete_annotation", { token, annotationId });
}

// ─── Shares ───

export async function createShareLink(request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("create_share_link", { token, request });
}

export async function getShareLink(linkToken: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("get_share_link", { token, linkToken });
}

export async function listShareLinks() {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("list_share_links", { token });
}

export async function revokeShareLink(linkId: string) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("revoke_share_link", { token, linkId });
}

// ─── Note Chat ───

export async function noteChat(viewpointId: string, messages: unknown[]) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("note_chat", { token, viewpointId, messages });
}


// ─── Compatibility layer for existing components ───

/**
 * Compatibility wrapper that mimics the browser fetch API
 * but routes requests through Tauri commands.
 * This allows existing components to work with minimal changes.
 */
export async function apiFetch(input: string | URL | Request, init?: RequestInit): Promise<Response> {
  const url = typeof input === "string" ? input : input instanceof URL ? input.toString() : input.url;
  
  // Parse the URL to extract the API path
  const path = url.replace(/^.*\/api\//, "");
  const segments = path.split("/").filter(Boolean);
  const method = init?.method?.toUpperCase() || "GET";
  const urlObject = new URL(url, window.location.origin);
  const query = urlObject.searchParams;
  
  // Extract body if present
  let body: unknown = undefined;
  if (init?.body) {
    try {
      body = JSON.parse(init.body as string);
    } catch {
      body = init.body;
    }
  }

  // Route to appropriate command
  try {
    let result: unknown;
    
    // Auth routes
    if (segments[0] === "auth") {
      if (method === "POST" && url.includes("/login")) {
        result = await login(body as LoginRequest);
      } else if (method === "POST" && url.includes("/register")) {
        result = await register(body as RegisterRequest);
      } else if (method === "POST" && url.includes("/logout")) {
        result = await logout();
      }
    }
    // Account routes
    else if (segments[0] === "account") {
      if (method === "GET" && segments.length === 1) {
        result = await getAccount();
      } else if (method === "PUT" && segments[1] === "profile") {
        result = await updateAccount(body);
      } else if (method === "PUT" && segments[1] === "password") {
        result = await updateAccount(body);
      } else if (method === "DELETE" && segments.length === 1) {
        result = await deleteAccount();
      }
    }
    // Books routes
    else if (segments[0] === "books") {
      if (method === "POST" && segments[1] === "upload" && init?.body instanceof FormData) {
        const file = init.body.get("file");
        if (!(file instanceof File)) {
          return new Response(JSON.stringify({ error: "未选择文件" }), { status: 400 });
        }
        const extension = file.name.split(".").pop()?.toUpperCase();
        const format = extension === "PDF" ? "PDF" : "EPUB";
        const title = file.name.replace(/\.[^.]+$/, "");
        const created = (await createBook({
          title,
          author: "",
          format,
          tags: [],
          synopsis: "",
        })) as ApiResponse<any>;
        if (!created.success || !created.data) {
          return new Response(JSON.stringify({ error: created.error ?? "导入失败" }), { status: 400 });
        }
        const bytes = new Uint8Array(await file.arrayBuffer());
        await uploadBookFile(created.data.id, file.name, bytes);
        return new Response(
          JSON.stringify({
            item: created.data,
            parseMode: "hard",
            toastMessage: "书籍已导入本地书库",
            previewSections: [],
          }),
          { status: 200, headers: { "Content-Type": "application/json" } }
        );
      } else if (method === "GET" && segments.length === 1) {
        result = await listBooks();
      } else if (method === "GET" && segments[2] === "access-url") {
        const data = await getBookFile(segments[1]);
        const bytes = data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength) as ArrayBuffer;
        const fileUrl = URL.createObjectURL(new Blob([bytes]));
        return new Response(JSON.stringify({ fileUrl }), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        });
      } else if (method === "POST" && segments[2] === "pdf-page-images" && segments[3] === "rebuild") {
        result = await rebuildPdfPageImages(segments[1]);
      } else if (method === "GET" && segments.length === 2) {
        result = await getBook(segments[1]);
      } else if (method === "POST" && segments.length === 1) {
        result = await createBook(body);
      } else if (method === "PUT" && segments.length === 2) {
        const updated = (await updateBook(segments[1], body)) as ApiResponse<any>;
        return new Response(JSON.stringify({ item: updated.data }), {
          status: updated.success ? 200 : 400,
          headers: { "Content-Type": "application/json" },
        });
      } else if (method === "DELETE" && segments.length === 2) {
        result = await deleteBook(segments[1]);
      } else if (method === "GET" && segments[2] === "file") {
        const data = await getBookFile(segments[1]);
        return new Response(data.buffer as ArrayBuffer, { status: 200 });
      } else if (method === "GET" && segments[2] === "cover") {
        const data = await getBookCover(segments[1]);
        return new Response(data.buffer as ArrayBuffer, { status: 200 });
      } else if (method === "GET" && segments[2] === "progress") {
        result = await getBookProgress(segments[1]);
      } else if (method === "PUT" && segments[2] === "progress") {
        result = await updateBookProgress(segments[1], (body as any)?.progress);
      }
    }
    // Highlights routes
    else if (segments[0] === "highlights") {
      if (method === "GET" && segments[2] === "references") {
        result = await getHighlightReferences(segments[1]);
      } else if (method === "GET" && segments.length === 1) {
        result = await listHighlights(body as any);
      } else if (method === "POST" && segments.length === 1) {
        result = await createHighlight(body);
      } else if (method === "PUT" && segments.length === 2) {
        result = await updateHighlight(segments[1], body);
      } else if (method === "DELETE" && segments.length === 2) {
        result = await deleteHighlight(segments[1]);
      }
    }
    // Viewpoints routes
    else if (segments[0] === "viewpoints") {
      if (method === "GET" && segments.length === 1) {
        result = await listViewpoints();
      } else if (method === "POST" && segments.length === 1) {
        result = await createViewpoint(body);
      } else if (method === "GET" && segments.length === 2) {
        result = await getViewpoint(segments[1]);
      } else if (method === "PUT" && segments.length === 2) {
        result = await updateViewpoint(segments[1], body);
      } else if (method === "DELETE" && segments.length === 2) {
        result = await deleteViewpoint(segments[1]);
      } else if (method === "GET" && segments[2] === "blocks") {
        result = await getViewpointBlocks(segments[1]);
      } else if (method === "PUT" && segments[2] === "blocks") {
        result = await updateViewpointBlocks(segments[1], (body as any)?.blocks);
      } else if (method === "POST" && segments[2] === "images") {
        // Image upload via FormData - pass through
        return originalFetch(input, init);
      }
    }
    // Articles routes
    else if (segments[0] === "articles") {
      if (method === "GET" && segments.length === 1) {
        const articles = (await listArticles({
          archived: query.get("archived") === "1" ? true : undefined,
          favorite: query.get("favorite") === "1" ? true : undefined,
          reading: query.get("reading") === "1" ? true : undefined,
        })) as ApiResponse<any[]>;
        return new Response(JSON.stringify({ items: articles.data ?? [] }), {
          status: articles.success ? 200 : 400,
          headers: { "Content-Type": "application/json" },
        });
      } else if (method === "POST" && segments[1] === "import") {
        const imported = (await importArticleFromUrl((body as any)?.url ?? "")) as ApiResponse<any>;
        if (!imported.success || !imported.data) {
          return new Response(JSON.stringify({ error: imported.error ?? "文章解析失败" }), {
            status: 400,
            headers: { "Content-Type": "application/json" },
          });
        }
        return new Response(JSON.stringify(imported.data), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        });
      } else if (method === "POST" && segments.length === 1) {
        result = await createArticle(body);
      } else if (method === "GET" && segments.length === 2) {
        result = await getArticle(segments[1]);
      } else if (method === "PUT" && segments.length === 2) {
        result = await updateArticle(segments[1], body);
      } else if (method === "DELETE" && segments.length === 2) {
        result = await deleteArticle(segments[1]);
      } else if (method === "POST" && url.includes("/bulk")) {
        // bulk operation
        result = { success: true };
      } else if (method === "PUT" && segments[2] === "progress") {
        result = await updateArticleProgress(segments[1], (body as any)?.progress);
      }
    }
    // Settings routes
    else if (segments[0] === "settings") {
      if (method === "GET" && segments[1] === "models") {
        result = await listModels();
      } else if (method === "POST" && segments[1] === "models" && segments[2] === "test") {
        const testBody = body as any;
        if (testBody?.modelId) {
          result = await testModel(testBody.modelId);
        } else {
          result = await testModelConfig(testBody);
        }
      } else if (method === "POST" && segments[1] === "models" && segments[3] === "test") {
        result = await testModel(segments[2]);
      } else if (method === "POST" && segments[1] === "models" && segments.length === 2) {
        result = await createModel(body);
      } else if (method === "PUT" && segments[1] === "models" && segments.length === 3) {
        result = await updateModel(segments[2], body);
      } else if (method === "DELETE" && segments[1] === "models" && segments.length === 3) {
        result = await deleteModel(segments[2]);
      } else if (method === "GET" && segments[1] === "model-bindings") {
        result = await getModelBindings();
      } else if (method === "PUT" && segments[1] === "model-bindings") {
        result = await setModelBinding(body);
      } else if (method === "GET" && segments[1] === "schedule") {
        result = await getSchedule();
      } else if (method === "PUT" && segments[1] === "schedule") {
        result = await setSchedule(body);
      } else if (method === "GET" && segments[1] === "archive") {
        result = await getArchiveSettings();
      } else if (method === "PUT" && segments[1] === "archive") {
        result = await setArchiveSettings(body);
      } else if (method === "GET" && segments[1] === "reader") {
        result = await getReaderSettings();
      } else if (method === "PUT" && segments[1] === "reader") {
        result = await setReaderSettings(body);
      } else if (method === "GET" && segments[1] === "share-endpoint") {
        const accountRes = await getAccount() as ApiResponse<any>;
        if (accountRes.success && accountRes.data) {
          result = {
            success: true,
            data: {
              host: accountRes.data.share_host ?? "127.0.0.1",
              port: accountRes.data.share_port ?? 20261,
            }
          };
        } else {
          result = { success: false, error: accountRes.error ?? "Failed to get share endpoint" };
        }
      } else if (method === "PUT" && segments[1] === "share-endpoint") {
        const reqBody = body as any;
        result = await updateAccount({
          share_host: reqBody.host,
          share_port: reqBody.port,
        });
      }
    }
    // Scout routes
    else if (segments[0] === "scout") {
      if (method === "GET" && segments[1] === "config") {
        result = await getScoutConfig();
      } else if (method === "PUT" && segments[1] === "config") {
        result = await updateScoutConfig(body);
      } else if (method === "GET" && segments[1] === "channels") {
        result = await listScoutChannels();
      } else if (method === "GET" && segments[1] === "sources") {
        result = await listScoutSources();
      } else if (method === "POST" && segments[1] === "sources" && (segments[2] === "test" || segments[3] === "test")) {
        result = { success: true };
      } else if (method === "POST" && segments[1] === "sources") {
        result = await createScoutSource(body);
      } else if (method === "PUT" && segments[1] === "sources" && segments.length === 3) {
        result = await updateScoutSource(segments[2], body);
      } else if (method === "DELETE" && segments[1] === "sources" && segments.length === 3) {
        result = await deleteScoutSource(segments[2]);
      } else if (method === "GET" && segments[1] === "tasks") {
        result = await listScoutTasks();
      } else if (method === "POST" && segments[1] === "tasks") {
        result = await createScoutTask(body);
      } else if (method === "PUT" && segments[1] === "tasks" && segments.length === 3) {
        result = await updateScoutTask(segments[2], body);
      } else if (method === "DELETE" && segments[1] === "tasks" && segments.length === 3) {
        result = await deleteScoutTask(segments[2]);
      } else if (method === "POST" && segments[1] === "tasks" && segments[3] === "toggle") {
        const tasks = (await listScoutTasks()) as ApiResponse<any[]>;
        const task = tasks.data?.find((item) => item.id === segments[2]);
        result = await updateScoutTask(segments[2], {
          status: task?.status === "paused" ? "active" : "paused",
        });
      } else if (method === "POST" && segments[1] === "tasks" && (segments[3] === "run" || segments.length === 3)) {
        result = await runScoutTask(segments[2]);
      } else if (method === "GET" && segments[1] === "entries") {
        result = await listScoutEntries(query.get("taskId") ?? (body as any)?.taskId);
      } else if (method === "GET" && segments[1] === "patches") {
        result = await listScoutPatches(query.get("taskId") ?? (body as any)?.taskId);
      } else if (method === "GET" && segments[1] === "articles") {
        result = await listScoutArticles(query.get("archived") === "1" ? true : (body as any)?.archived);
      } else if (method === "GET" && segments[1] === "credentials") {
        result = await getScoutCredentials();
      } else if (method === "POST" && segments[1] === "credentials") {
        result = await createScoutCredential(body);
      } else if (method === "DELETE" && segments[1] === "credentials" && segments.length === 3) {
        result = await deleteScoutCredential(segments[2]);
      } else if (method === "POST" && segments[1] === "patches" && segments[3] === "approve") {
        result = await approvePatch(segments[2]);
      } else if (method === "POST" && segments[1] === "patches" && segments[3] === "reject") {
        result = await rejectPatch(segments[2]);
      } else if (method === "POST" && segments[1] === "patches" && segments[3] === "expand") {
        result = await expandPatch(segments[2]);
      }
    }
    // Preferences routes
    else if (segments[0] === "preferences") {
      if (method === "GET" && segments[1] === "reader") {
        result = await getReaderSettings();
      } else if (method === "PUT" && segments[1] === "reader") {
        result = await setReaderSettings(body);
      } else if (method === "GET" && segments[1] === "ui") {
        result = await getUiPreferences();
      } else if (method === "PUT" && segments[1] === "ui") {
        result = await setUiPreferences(body);
      } else if (method === "GET" && segments[1] === "reader-layout") {
        result = { success: true, data: null };
      } else if (method === "PUT" && segments[1] === "reader-layout") {
        result = { success: true };
      } else if (method === "GET" && segments[1] === "knowledge-note") {
        result = { success: true, data: null };
      } else if (method === "PUT" && segments[1] === "knowledge-note") {
        result = { success: true };
      }
    }
    // Graph routes
    else if (segments[0] === "graph") {
      result = await getGraphData();
    }
    // Import routes
    else if (segments[0] === "import") {
      if (method === "GET" && segments[1] === "sources") {
        result = await listImportSources();
      } else if (method === "POST" && segments[1] === "sources") {
        result = await createImportSource(body);
      } else if (method === "POST" && url.includes("/upload")) {
        result = { success: true };
      } else if (method === "DELETE" && segments[1] === "sources" && segments.length === 3) {
        result = await deleteImportSource(segments[2]);
      } else if (method === "GET" && segments[1] === "notes") {
        result = { success: true, data: [] };
      } else if (method === "GET" && segments[1] === "jobs" && segments.length === 2) {
        result = await getScoutJobStatus(query.get("taskId") ?? "");
      } else if (method === "GET" && segments[1] === "jobs" && segments.length === 3) {
        result = await getImportJobStatus(segments[2]);
      } else if (method === "POST" && segments[1] === "jobs" && segments[3] === "cancel") {
        result = { success: true };
      } else if (method === "POST" && segments[1] === "sources" && segments[3] === "sync") {
        result = await startImport(segments[2]);
      } else if (method === "POST" && segments[1] === "jobs") {
        result = await startImport((body as any)?.sourceId);
      }
    }
    // Publish routes
    else if (segments[0] === "publish") {
      if (method === "GET" && segments[1] === "targets") {
        result = await listPublishTargets();
      } else if (method === "POST" && segments[1] === "targets") {
        result = await createPublishTarget(body);
      } else if (method === "PUT" && segments[1] === "targets" && segments.length === 3) {
        result = await updatePublishTarget(segments[2], body);
      } else if (method === "DELETE" && segments[1] === "targets" && segments.length === 3) {
        result = await deletePublishTarget(segments[2]);
      } else if (method === "GET" && segments[1] === "tasks") {
        result = await listPublishTasks();
      } else if (method === "POST" && segments[1] === "tasks") {
        result = await createPublishTask(body);
      } else if (method === "PUT" && segments[1] === "tasks" && segments.length === 3) {
        result = await updatePublishTask(segments[2], body);
      } else if (method === "DELETE" && segments[1] === "tasks" && segments.length === 3) {
        result = await deletePublishTask(segments[2]);
      } else if (method === "POST" && segments[1] === "tasks" && (segments[3] === "publish" || segments[3] === "trigger")) {
        result = await publishNow(segments[2]);
      } else if (method === "GET" && segments[1] === "records") {
        result = await listPublishRecords();
      }
    }
    // Aggregate routes
    else if (segments[0] === "aggregate") {
      if (method === "GET") {
        result = await getAggregateStatus();
      } else if (method === "POST") {
        result = await runAggregate(body);
      }
    }
    // Annotations routes
    else if (segments[0] === "annotations") {
      if (method === "GET" && segments.length === 1) {
        result = await listAnnotations((body as any)?.viewpointId);
      } else if (method === "GET" && segments.length === 2) {
        result = await listAnnotations(segments[1]);
      } else if (method === "POST" && segments.length === 1) {
        result = await createAnnotation(body);
      } else if (method === "POST" && segments.length === 2) {
        result = await createAnnotation({ ...(body as Record<string, unknown>), viewpointId: segments[1] });
      } else if (method === "DELETE" && segments.length === 2) {
        result = await deleteAnnotation(segments[1]);
      }
    }
    // Note chat routes
    else if (segments[0] === "note-chat") {
      if (method === "POST" && segments.length === 2) {
        result = await noteChat(segments[1], (body as any)?.messages);
      }
    }
    // Shares routes
    else if (segments[0] === "shares") {
      if (method === "GET" && segments.length === 1) {
        result = await listShareLinks();
      } else if (method === "POST" && segments.length === 1) {
        result = await createShareLink(body);
      } else if (method === "DELETE" && segments.length === 2) {
        result = await revokeShareLink(segments[1]);
      }
    }
    // Translation routes
    else if (segments[0] === "translations") {
      if (method === "POST" && segments[1] === "books" && segments[3] === "prefetch") {
        const requested = (body as any)?.sectionIndexes ?? [(body as any)?.sectionIndex ?? 0];
        const items = [];
        for (const sectionIndex of requested) {
          const translated = (await translateBookSection(segments[2], Number(sectionIndex), (body as any)?.targetLanguage ?? "zh-CN")) as ApiResponse<any>;
          if (!translated.success || !translated.data) {
            return new Response(JSON.stringify({ error: translated.error ?? "翻译失败" }), {
              status: 400,
              headers: { "Content-Type": "application/json" },
            });
          }
          items.push(translated.data);
        }
        return new Response(JSON.stringify({ items, toc: null }), {
          status: 200,
          headers: { "Content-Type": "application/json" },
        });
      } else if (method === "POST" && segments[1] === "articles" && segments[3] === "prefetch") {
        const translated = (await translateArticle(segments[2], 0, (body as any)?.targetLanguage ?? "zh-CN")) as ApiResponse<any>;
        if (!translated.success || !translated.data) {
          return new Response(JSON.stringify({ error: translated.error ?? "翻译失败" }), {
            status: 400,
            headers: { "Content-Type": "application/json" },
          });
        }
        let content = [];
        try {
          content = JSON.parse(translated.data.content);
        } catch {
          content = [];
        }
        const article = (await getArticle(segments[2])) as ApiResponse<any>;
        return new Response(
          JSON.stringify({ content, translatedTitle: article.data?.translatedTitle ?? article.data?.title }),
          { status: 200, headers: { "Content-Type": "application/json" } }
        );
      } else if (method === "POST") {
        const b = body as any;
        if (b?.bookId) {
          result = await translateBookSection(b.bookId, b.sectionIndex, b.targetLanguage);
        } else if (b?.articleId) {
          result = await translateArticle(b.articleId, b.sectionIndex, b.targetLanguage);
        }
      } else if (method === "GET" && segments.length === 2) {
        result = await getTranslation(segments[1]);
      }
    }
    // System routes
    else if (segments[0] === "system") {
      if (method === "GET") {
        result = await getSystemInfo();
      } else if (method === "POST" && url.includes("/export")) {
        result = await exportData((body as any)?.exportPath);
      } else if (method === "POST" && url.includes("/import")) {
        result = await importData((body as any)?.importPath);
      }
    }
    // Fallback
    else {
      console.warn(`Unhandled API route: ${method} ${url}`);
      return new Response(JSON.stringify({ error: "Not implemented" }), { status: 501 });
    }

    return routeResponse(result);
  } catch (error) {
    return new Response(
      JSON.stringify({ error: error instanceof Error ? error.message : String(error) }),
      { status: 500, headers: { "Content-Type": "application/json" } }
    );
  }
}

// Override global fetch for API routes
const originalFetch = window.fetch;
window.fetch = async function(input: string | URL | Request, init?: RequestInit): Promise<Response> {
  const url = typeof input === "string" ? input : input instanceof URL ? input.toString() : input.url;
  
  if (url.startsWith("/api/")) {
    return apiFetch(url, init);
  }
  
  return originalFetch(input, init);
};

export async function updateScoutTask(taskId: string, request: unknown) {
  const token = getAuthToken();
  if (!token) throw new Error("Not authenticated");
  return invoke("update_task", { token, taskId, request });
}
