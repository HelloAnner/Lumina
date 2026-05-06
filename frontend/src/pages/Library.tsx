import { useEffect, useState } from "react";
import { listBooks, ApiResponse } from "@/lib/api";
import { LibraryClient } from "@/components/library/library-client";
import type { Book } from "@/types/store-types";

export default function LibraryPage() {
  const [books, setBooks] = useState<Book[] | null>(null);

  useEffect(() => {
    const load = async () => {
      try {
        const result = (await listBooks()) as ApiResponse<Book[]>;
        setBooks(result.success ? result.data ?? [] : []);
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
