import { useEffect, useState } from "react";
import {
  listScoutTasks,
  listScoutPatches,
  listScoutSources,
  listViewpoints,
  listScoutArticles,
  ApiResponse,
} from "@/lib/api";
import { ScoutClient } from "@/components/scout/scout-client";
import type { ScoutTask, ScoutPatch, ScoutSource, ScoutArticle, Viewpoint } from "@/types/store-types";

export default function ScoutPage() {
  const [data, setData] = useState<{
    tasks: ScoutTask[];
    patches: ScoutPatch[];
    sources: ScoutSource[];
    viewpoints: Viewpoint[];
    articles: ScoutArticle[];
  } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const [tasksRes, patchesRes, sourcesRes, viewpointsRes, articlesRes] =
          await Promise.all([
            listScoutTasks() as Promise<ApiResponse<ScoutTask[]>>,
            listScoutPatches() as Promise<ApiResponse<ScoutPatch[]>>,
            listScoutSources() as Promise<ApiResponse<ScoutSource[]>>,
            listViewpoints() as Promise<ApiResponse<Viewpoint[]>>,
            listScoutArticles() as Promise<ApiResponse<ScoutArticle[]>>,
          ]);

        setData({
          tasks: tasksRes.success ? (tasksRes.data ?? []) : [],
          patches: patchesRes.success ? (patchesRes.data ?? []) : [],
          sources: sourcesRes.success ? (sourcesRes.data ?? []) : [],
          viewpoints: viewpointsRes.success ? (viewpointsRes.data ?? []) : [],
          articles: articlesRes.success ? (articlesRes.data ?? []) : [],
        });
      } catch {
        setData({ tasks: [], patches: [], sources: [], viewpoints: [], articles: [] });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, []);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading scout...</div>
      </div>
    );
  }

  if (!data) return null;

  return (
    <div className="h-screen bg-background">
      <ScoutClient
        initialTasks={data.tasks}
        initialPatches={data.patches}
        initialSources={data.sources}
        initialViewpoints={data.viewpoints}
        initialArticles={data.articles}
      />
    </div>
  );
}
