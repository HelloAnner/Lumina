import { useParams, useNavigate } from "react-router-dom";
import { useEffect, useState } from "react";
import {
  getBook,
  listHighlights,
  getBookProgress,
  getUiPreferences,
  getReaderSettings,
  ApiResponse,
} from "@/lib/api";
import { ReaderClient } from "@/components/reader/reader-client";
import type { Book, Highlight, ReaderSettings } from "@/types/store-types";
import type { ReaderProgressRecord } from "@/lib/reading-progress";
import type { ReaderLayoutState, UiPreferences } from "@/types/preferences";

export default function ReaderPage() {
  const { bookId } = useParams<{ bookId: string }>();
  const navigate = useNavigate();
  const [data, setData] = useState<{
    book: Book;
    highlights: Highlight[];
    progress: ReaderProgressRecord;
    widths: UiPreferences;
    layout: ReaderLayoutState;
    settings?: ReaderSettings;
  } | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!bookId) return;
    const load = async () => {
      try {
        const [bookRes, highlightsRes, progressRes, widthsRes, settingsRes] =
          await Promise.all([
            getBook(bookId) as Promise<ApiResponse<Book>>,
            listHighlights({ bookId }) as Promise<ApiResponse<Highlight[]>>,
            getBookProgress(bookId) as Promise<ApiResponse<ReaderProgressRecord>>,
            getUiPreferences() as Promise<ApiResponse<UiPreferences>>,
            getReaderSettings() as Promise<ApiResponse<ReaderSettings>>,
          ]);

        if (!bookRes.success || !bookRes.data) {
          setError("Book not found");
          return;
        }

        setData({
          book: bookRes.data,
          highlights: highlightsRes.success ? (highlightsRes.data ?? []) : [],
          progress: progressRes.success
            ? (progressRes.data ?? {
                id: `book-progress-${bookId}`,
                progress: 0,
                currentPageIndex: 0,
                currentSectionIndex: 0,
                currentParagraphIndex: 0,
              })
            : {
                id: `book-progress-${bookId}`,
                progress: 0,
                currentPageIndex: 0,
                currentSectionIndex: 0,
                currentParagraphIndex: 0,
              },
          widths: widthsRes.success
            ? (widthsRes.data ?? {
                knowledgeTreeWidth: 240,
                knowledgeListWidth: 280,
                readerTocWidth: 240,
                readerHighlightsWidth: 320,
                articleOutlineWidth: 220,
                articleSortBy: "lastRead",
              })
            : {
                knowledgeTreeWidth: 240,
                knowledgeListWidth: 280,
                readerTocWidth: 240,
                readerHighlightsWidth: 320,
                articleOutlineWidth: 220,
                articleSortBy: "lastRead",
              },
          layout: {
            outlineCollapsed: false,
            notesCollapsed: false,
          },
          settings: settingsRes.success ? settingsRes.data : undefined,
        });
      } catch (e) {
        setError(e instanceof Error ? e.message : "Failed to load book");
      } finally {
        setLoading(false);
      }
    };
    load();
  }, [bookId]);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading book...</div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-center space-y-4">
          <p className="text-muted-foreground">{error || "Book not found"}</p>
          <button
            onClick={() => navigate("/library")}
            className="text-sm text-primary hover:underline"
          >
            Back to Library
          </button>
        </div>
      </div>
    );
  }

  return (
    <ReaderClient
      book={data.book}
      highlights={data.highlights}
      initialProgress={data.progress}
      initialWidths={data.widths}
      initialLayout={data.layout}
      settings={data.settings}
    />
  );
}
