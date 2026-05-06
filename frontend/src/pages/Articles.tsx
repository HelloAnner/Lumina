import { useEffect, useState } from "react";
import { useSearchParams } from "react-router-dom";
import { listScoutArticles, listScoutSources, ApiResponse } from "@/lib/api";
import { ArticlesClient, type ArticleSourceFolder } from "@/components/articles/articles-client";
import type { ScoutArticle, ScoutSource } from "@/types/store-types";

export default function ArticlesPage() {
  const [searchParams] = useSearchParams();
  const sourceId = searchParams.get("sourceId");
  const [data, setData] = useState<{
    folders: ArticleSourceFolder[];
    articles: ScoutArticle[];
  } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const [sourcesRes, articlesRes] = await Promise.all([
          listScoutSources() as Promise<ApiResponse<ScoutSource[]>>,
          sourceId
            ? (listScoutArticles() as Promise<ApiResponse<ScoutArticle[]>>)
            : Promise.resolve({ success: true, data: [] } as ApiResponse<ScoutArticle[]>),
        ]);

        const folders: ArticleSourceFolder[] = (sourcesRes.success ? (sourcesRes.data ?? []) : []).map(
          (s: ScoutSource) => ({
            sourceId: s.id,
            kind: "source" as const,
            name: s.name,
            endpoint: s.endpoint,
            protocol: s.protocol,
            status: s.status,
            articleCount: s.articleCount ?? 0,
            lastFetchedAt: s.lastFetchedAt,
            lastArticleAt: s.lastArticleAt,
          })
        );
        setData({
          folders,
          articles: articlesRes.success ? (articlesRes.data ?? []) : [],
        });
      } catch {
        setData({ folders: [], articles: [] });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, [sourceId]);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-base">
        <div className="text-muted animate-pulse">Loading articles...</div>
      </div>
    );
  }

  if (!data) return null;

  return (
    <div className="min-h-screen bg-base">
      <ArticlesClient
        initialFolders={data.folders}
        initialArticles={data.articles}
        initialSourceId={sourceId}
      />
    </div>
  );
}
