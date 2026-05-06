import { useEffect, useState } from "react";
import {
  listPublishTargets,
  listPublishTasks,
  listViewpoints,
  listPublishRecords,
  ApiResponse,
} from "@/lib/api";
import { PublishClient } from "@/components/publish/publish-client";
import type { PublishTarget, PublishTask, Viewpoint, PublishRecord } from "@/types/store-types";

export default function PublishPage() {
  const [data, setData] = useState<{
    targets: PublishTarget[];
    tasks: PublishTask[];
    viewpoints: Viewpoint[];
    records: PublishRecord[];
  } | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      try {
        const [targetsRes, tasksRes, viewpointsRes] = await Promise.all([
          listPublishTargets() as Promise<ApiResponse<PublishTarget[]>>,
          listPublishTasks() as Promise<ApiResponse<PublishTask[]>>,
          listViewpoints() as Promise<ApiResponse<Viewpoint[]>>,
        ]);

        const targets = targetsRes.success ? (targetsRes.data ?? []) : [];
        const tasks = tasksRes.success ? (tasksRes.data ?? []) : [];

        let records: PublishRecord[] = [];
        if (tasks.length > 0) {
          const recordsRes = (await listPublishRecords()) as ApiResponse<PublishRecord[]>;
          records = recordsRes.success ? (recordsRes.data ?? []) : [];
        }

        setData({
          targets,
          tasks,
          viewpoints: viewpointsRes.success ? (viewpointsRes.data ?? []) : [],
          records,
        });
      } catch {
        setData({ targets: [], tasks: [], viewpoints: [], records: [] });
      } finally {
        setLoading(false);
      }
    };
    load();
  }, []);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-background">
        <div className="text-muted-foreground animate-pulse">Loading publish...</div>
      </div>
    );
  }

  if (!data) return null;

  return (
    <div className="min-h-screen bg-background">
      <PublishClient
        targets={data.targets}
        tasks={data.tasks}
        viewpoints={data.viewpoints}
        initialRecords={data.records}
      />
    </div>
  );
}
