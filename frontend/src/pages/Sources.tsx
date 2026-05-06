import { useEffect, useState } from "react";
import {
  listScoutSources,
  listScoutChannels,
  getScoutCredentials,
  ApiResponse,
} from "@/lib/api";
import { SourcesClient } from "@/components/sources/sources-client";
import type { ScoutSource, ScoutChannel, ScoutCredential } from "@/types/store-types";

export default function SourcesPage() {
  const [data, setData] = useState<{
    sources: ScoutSource[];
    channels: ScoutChannel[];
    credentials: ScoutCredential[];
  } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const [sourcesRes, channelsRes, credentialsRes] = await Promise.all([
          listScoutSources() as Promise<ApiResponse<ScoutSource[]>>,
          listScoutChannels() as Promise<ApiResponse<ScoutChannel[]>>,
          getScoutCredentials() as Promise<ApiResponse<ScoutCredential[]>>,
        ]);

        setData({
          sources: sourcesRes.success ? (sourcesRes.data ?? []) : [],
          channels: channelsRes.success ? (channelsRes.data ?? []) : [],
          credentials: credentialsRes.success ? (credentialsRes.data ?? []) : [],
        });
      } catch {
        setData({ sources: [], channels: [], credentials: [] });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, []);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading sources...</div>
      </div>
    );
  }

  if (!data) return null;

  return (
    <div className="h-screen bg-background">
      <SourcesClient
        initialSources={data.sources}
        initialChannels={data.channels}
        credentials={data.credentials}
      />
    </div>
  );
}
