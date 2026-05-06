import { useEffect, useState } from "react";
import { getGraphData, ApiResponse } from "@/lib/api";
import { GraphClient } from "@/components/graph/graph-client";

export default function GraphPage() {
  const [data, setData] = useState<{ nodes: any[]; links: any[] } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const res = (await getGraphData()) as ApiResponse<{ nodes: any[]; links: any[] }>;
        if (res.success && res.data) {
          setData(res.data);
        } else {
          setData({ nodes: [], links: [] });
        }
      } catch {
        setData({ nodes: [], links: [] });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, []);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading graph...</div>
      </div>
    );
  }

  if (!data) return null;

  return (
    <div className="min-h-screen bg-background">
      <GraphClient nodes={data.nodes} links={data.links} />
    </div>
  );
}
