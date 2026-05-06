import { useEffect, useState } from "react";
import { listViewpoints, getUiPreferences, ApiResponse } from "@/lib/api";
import { KnowledgeClient } from "@/components/knowledge/knowledge-client";
import { useLocation } from "react-router-dom";
import type { Viewpoint } from "@/types/store-types";

export default function KnowledgePage() {
  const { search } = useLocation();
  const [data, setData] = useState<{
    viewpoints: Viewpoint[];
    selection: { viewpointId?: string; importedNoteId?: string };
    widths: { knowledgeTreeWidth: number; knowledgeListWidth: number };
  } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const [viewpointsRes, prefsRes] = await Promise.all([
          listViewpoints() as Promise<ApiResponse<Viewpoint[]>>,
          getUiPreferences() as Promise<
            ApiResponse<{
              knowledgeTreeWidth: number;
              knowledgeListWidth: number;
            }>
          >,
        ]);

        const params = new URLSearchParams(search);
        const viewpointId = params.get("v") ?? undefined;
        const importedNoteId = params.get("note") ?? undefined;

        setData({
          viewpoints: viewpointsRes.success ? (viewpointsRes.data ?? []) : [],
          selection: { viewpointId, importedNoteId },
          widths: prefsRes.success
            ? {
                knowledgeTreeWidth: prefsRes.data?.knowledgeTreeWidth ?? 240,
                knowledgeListWidth: prefsRes.data?.knowledgeListWidth ?? 280,
              }
            : { knowledgeTreeWidth: 240, knowledgeListWidth: 280 },
        });
      } catch {
        setData({
          viewpoints: [],
          selection: {},
          widths: { knowledgeTreeWidth: 240, knowledgeListWidth: 280 },
        });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, [search]);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading knowledge...</div>
      </div>
    );
  }

  if (!data) return null;

  const selected = data.viewpoints.find((v) => v.id === data.selection.viewpointId);

  return (
    <div className="h-screen bg-background">
      <KnowledgeClient
        initialViewpoints={data.viewpoints}
        initialSelection={data.selection}
        initialWidths={data.widths}
        initialSelected={selected}
        initialImportedNoteId={data.selection.importedNoteId}
        unconfirmed={[]}
      />
    </div>
  );
}
