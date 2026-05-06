use serde::{Deserialize, Serialize};

pub type ReaderTheme = String;
pub type HighlightColor = String;
pub type BookFormat = String;
pub type ModelCategory = String;
pub type TranslationDisplayMode = String;
pub type ModelFeature = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_schedule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregate_cron: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_retention_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_archive_after_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub user_id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub format: String,
    pub file_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_variant: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<i64>,
    pub read_progress: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_read_at: Option<String>,
    pub tags: Vec<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synopsis: Option<String>,
    pub toc: Vec<TocItem>,
    pub content: Vec<ReaderSection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_bucket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_key: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TocItem {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReaderSection {
    pub id: String,
    pub title: String,
    pub page_index: i64,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<ReaderSectionBlock>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ReaderSectionBlock {
    #[serde(rename = "paragraph")]
    Paragraph { text: String },
    #[serde(rename = "image")]
    Image {
        src: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        object_key: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        external_url: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        alt: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        width: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        height: Option<i64>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Highlight {
    pub id: String,
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_section_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterpart_content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterpart_para_offset_start: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterpart_para_offset_end: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_rects: Option<Vec<PdfHighlightRect>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub para_offset_start: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub para_offset_end: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfi_range: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter_href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_object_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_alt: Option<String>,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub color: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfHighlightRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Viewpoint {
    pub id: String,
    pub user_id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub is_folder: bool,
    pub is_candidate: bool,
    pub sort_order: i64,
    pub highlight_count: i64,
    pub article_content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_blocks: Option<Vec<NoteBlock>>,
    pub related_book_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synthesized_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum NoteBlock {
    #[serde(rename = "heading")]
    Heading { id: String, sort_order: i64, level: i64, text: String },
    #[serde(rename = "paragraph")]
    Paragraph { id: String, sort_order: i64, text: String },
    #[serde(rename = "quote")]
    Quote { id: String, sort_order: i64, text: String },
    #[serde(rename = "highlight")]
    HighlightBlock { id: String, sort_order: i64, text: String, #[serde(skip_serializing_if = "Option::is_none")] label: Option<String> },
    #[serde(rename = "insight")]
    Insight { id: String, sort_order: i64, text: String, #[serde(skip_serializing_if = "Option::is_none")] label: Option<String> },
    #[serde(rename = "code")]
    Code { id: String, sort_order: i64, #[serde(skip_serializing_if = "Option::is_none")] language: Option<String>, code: String },
    #[serde(rename = "divider")]
    Divider { id: String, sort_order: i64 },
    #[serde(rename = "bullet-list")]
    BulletList { id: String, sort_order: i64, items: Vec<ListItemContent> },
    #[serde(rename = "ordered-list")]
    OrderedList { id: String, sort_order: i64, items: Vec<ListItemContent>, #[serde(skip_serializing_if = "Option::is_none")] start: Option<i64> },
    #[serde(rename = "task-list")]
    TaskList { id: String, sort_order: i64, items: Vec<ListItemContent> },
    #[serde(rename = "toggle")]
    Toggle { id: String, sort_order: i64, title: String, children: Vec<NoteBlock> },
    #[serde(rename = "image")]
    ImageBlock { id: String, sort_order: i64, object_key: String, #[serde(skip_serializing_if = "Option::is_none")] external_url: Option<String>, original_name: String, #[serde(skip_serializing_if = "Option::is_none")] alt: Option<String> },
    #[serde(rename = "callout")]
    Callout { id: String, sort_order: i64, callout_type: String, #[serde(skip_serializing_if = "Option::is_none")] title: Option<String>, foldable: bool, default_folded: bool, children: Vec<NoteBlock> },
    #[serde(rename = "task")]
    Task { id: String, sort_order: i64, items: Vec<TaskItem> },
    #[serde(rename = "table")]
    Table { id: String, sort_order: i64, headers: Vec<String>, rows: Vec<Vec<String>>, alignments: Vec<String> },
    #[serde(rename = "mermaid")]
    Mermaid { id: String, sort_order: i64, code: String },
    #[serde(rename = "math")]
    Math { id: String, sort_order: i64, latex: String, inline: bool },
    #[serde(rename = "excalidraw")]
    Excalidraw { id: String, sort_order: i64, source_path: String, #[serde(skip_serializing_if = "Option::is_none")] svg_object_key: Option<String>, fallback_text: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListItemContent {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<ListItemContent>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskItem {
    pub status: String,
    pub raw_status: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminder_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<TaskItem>>,
    pub indent: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub id: String,
    pub user_id: String,
    pub category: String,
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelBinding {
    pub id: String,
    pub user_id: String,
    pub feature: String,
    pub model_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReaderSettings {
    pub user_id: String,
    pub font_size: i64,
    pub line_height: f64,
    pub font_family: String,
    pub theme: String,
    pub navigation_mode: String,
    pub translation_view: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight_shortcuts: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyboard_shortcuts: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutArticle {
    pub id: String,
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<String>,
    pub source_id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    pub source_url: String,
    pub channel_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    pub topics: Vec<String>,
    pub summary: String,
    pub content: Vec<ArticleSection>,
    pub read_progress: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_read_position: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_read_at: Option<String>,
    pub highlight_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_image: Option<String>,
    pub reading: bool,
    pub favorite: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favorited_at: Option<String>,
    pub archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translation_view: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated_title: Option<String>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ArticleSection {
    #[serde(rename = "heading")]
    Heading { id: String, #[serde(skip_serializing_if = "Option::is_none")] level: Option<i64>, #[serde(skip_serializing_if = "Option::is_none")] text: Option<String> },
    #[serde(rename = "paragraph")]
    Paragraph { id: String, #[serde(skip_serializing_if = "Option::is_none")] text: Option<String> },
    #[serde(rename = "image")]
    ArticleImage { id: String, #[serde(skip_serializing_if = "Option::is_none")] src: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] asset_id: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] object_key: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] alt: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] width: Option<i64>, #[serde(skip_serializing_if = "Option::is_none")] height: Option<i64> },
    #[serde(rename = "code")]
    CodeSection { id: String, #[serde(skip_serializing_if = "Option::is_none")] language: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] text: Option<String> },
    #[serde(rename = "blockquote")]
    Blockquote { id: String, #[serde(skip_serializing_if = "Option::is_none")] text: Option<String> },
    #[serde(rename = "list")]
    List { id: String, #[serde(skip_serializing_if = "Option::is_none")] items: Option<Vec<String>> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleTopic {
    pub id: String,
    pub user_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub article_count: i64,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutChannel {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub protocol: String,
    pub origin: String,
    pub tags: Vec<String>,
    pub endpoint_template: String,
    pub params: Vec<ScoutChannelParam>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_fetch_cron: Option<String>,
    pub requires_credential: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_type: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutChannelParam {
    pub name: String,
    pub label: String,
    pub placeholder: String,
    pub required: bool,
    pub input_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<ParamOption>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutCredential {
    pub id: String,
    pub user_id: String,
    pub type_: String,
    pub name: String,
    pub credentials: serde_json::Value,
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_verified_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutSource {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub channel_id: String,
    pub protocol: String,
    pub endpoint: String,
    pub param_values: serde_json::Value,
    pub status: String,
    pub include_keywords: Vec<String>,
    pub exclude_keywords: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_fetched_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    pub total_fetched: i64,
    pub total_patches: i64,
    #[serde(default)]
    pub article_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_article_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutTask {
    pub id: String,
    pub user_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub status: String,
    pub source_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_cron: Option<String>,
    pub scope_viewpoint_ids: Vec<String>,
    pub relevance_threshold: f64,
    pub max_patches_per_run: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_run_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_at: Option<String>,
    pub total_runs: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutEntry {
    pub id: String,
    pub user_id: String,
    pub source_id: String,
    pub task_id: String,
    pub source_url: String,
    pub normalized_url: String,
    pub content_hash: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    pub extracted_tags: Vec<String>,
    pub matched_viewpoints: Vec<MatchedViewpoint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_id: Option<String>,
    pub fetched_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyzed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedViewpoint {
    pub viewpoint_id: String,
    pub relevance_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutPatch {
    pub id: String,
    pub user_id: String,
    pub entry_id: String,
    pub source_id: String,
    pub task_id: String,
    pub target_viewpoint_id: String,
    pub target_viewpoint_title: String,
    pub status: String,
    pub relevance_score: f64,
    pub title: String,
    pub rationale: String,
    pub suggested_blocks: Vec<NoteBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insert_after_block_id: Option<String>,
    pub source_snapshot: SourceSnapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread: Option<Vec<PatchThreadMessage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSnapshot {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    pub excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchThreadMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_blocks: Option<Vec<NoteBlock>>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutConfig {
    pub user_id: String,
    pub enabled: bool,
    pub sync_interval_minutes: i64,
    pub default_relevance_threshold: f64,
    pub daily_patch_limit: i64,
    pub entry_retention_days: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rsshub_base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutJob {
    pub id: String,
    pub user_id: String,
    pub task_id: String,
    pub source_ids: Vec<String>,
    pub triggered_by: String,
    pub status: String,
    pub stages: ScoutJobStages,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub started_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutJobStages {
    pub fetch: StageStats,
    pub analyze: StageStats,
    pub patch: PatchStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageStats {
    pub total: i64,
    pub completed: i64,
    pub errors: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchStats {
    pub total: i64,
    pub generated: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishTarget {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub type_: String,
    pub endpoint_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_header: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_config: Option<serde_json::Value>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishTask {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub viewpoint_ids: Vec<String>,
    pub target_id: String,
    pub format: String,
    pub trigger_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cron_expr: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_change_delay: Option<i64>,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishRecord {
    pub id: String,
    pub task_id: String,
    pub triggered_by: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_msg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_version: Option<String>,
    pub executed_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub user_id: String,
    pub viewpoint_id: String,
    pub mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_block_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_text: Option<String>,
    pub comment: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: String,
    pub token: String,
    pub owner_user_id: String,
    pub resource_type: String,
    pub resource_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_accessed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSourceStats {
    pub note_count: i64,
    pub image_count: i64,
    pub viewpoint_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSource {
    pub id: String,
    pub user_id: String,
    pub type_: String,
    pub name: String,
    pub path: String,
    pub exclude_patterns: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sync_at: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<ImportSourceStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportJob {
    pub id: String,
    pub user_id: String,
    pub source_id: String,
    pub status: String,
    pub stage: String,
    pub progress: ImportProgress,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ImportResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub started_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImportProgress {
    pub total_files: i64,
    pub total_images: i64,
    pub processed: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_file: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported_notes: i64,
    pub imported_images: i64,
    pub new_viewpoints: i64,
    pub linked_viewpoints: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregateJob {
    pub id: String,
    pub user_id: String,
    pub status: String,
    pub stage: String,
    pub processed: i64,
    pub total: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}
