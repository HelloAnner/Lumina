export type ArticleSortBy = "lastRead" | "created"
export type ReaderLayoutResourceType = "book" | "article"

export interface UiPreferences {
  knowledgeTreeWidth: number
  knowledgeListWidth: number
  readerTocWidth: number
  readerHighlightsWidth: number
  articleOutlineWidth: number
  articleSortBy: ArticleSortBy
}

export interface KnowledgeNoteState {
  outlineCollapsed: boolean
  scrollTop: number
  anchorHeadingId?: string
}

export interface ReaderLayoutState {
  outlineCollapsed: boolean
  notesCollapsed: boolean
}

export const DEFAULT_PREFERENCES: UiPreferences = {
  knowledgeTreeWidth: 240,
  knowledgeListWidth: 280,
  readerTocWidth: 240,
  readerHighlightsWidth: 320,
  articleOutlineWidth: 220,
  articleSortBy: "lastRead"
}

export const DEFAULT_KNOWLEDGE_NOTE_STATE: KnowledgeNoteState = {
  outlineCollapsed: true,
  scrollTop: 0
}

export const DEFAULT_READER_LAYOUT_STATE: ReaderLayoutState = {
  outlineCollapsed: false,
  notesCollapsed: false
}
