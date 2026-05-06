import { useEffect, useState } from "react";
import { listBooks, getBookCover, ApiResponse } from "@/lib/api";
import { LibraryClient } from "@/components/library/library-client";
import type { Book } from "@/types/store-types";

export default function LibraryPage() {
  const [books, setBooks] = useState<(Book & { coverUrl?: string })[] | null>(null);

  useEffect(() => {
    const load = async () => {
      try {
        const result = (await listBooks()) as ApiResponse<Book[]>;
        const bookList = result.success ? (result.data ?? []) : [];

        // 获取每本书的封面
        const booksWithCover = await Promise.all(
          bookList.map(async (book) => {
            if (!book.coverPath) return book;
            try {
              const coverData = await getBookCover(book.id);
              const blob = new Blob([coverData.buffer as ArrayBuffer], { type: "image/jpeg" });
              const coverUrl = URL.createObjectURL(blob);
              return { ...book, coverUrl };
            } catch {
              return book;
            }
          })
        );

        setBooks(booksWithCover);
      } catch {
        setBooks([]);
      }
    };
    void load();
  }, []);

  if (!books) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-base">
        <div className="text-sm text-muted">正在载入书库...</div>
      </div>
    );
  }

  return <LibraryClient initialBooks={books} />;
}
