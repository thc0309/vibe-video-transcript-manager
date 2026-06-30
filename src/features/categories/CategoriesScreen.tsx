import { useEffect, useState } from "react";

import {
  listCategories,
  listTags,
  mergeTag,
  updateCategory,
  updateTag,
  type AppLanguage,
  type CategoryRecord,
  type TagRecord,
} from "../../lib/tauri";

export interface CategoriesApi {
  listCategories: () => Promise<CategoryRecord[]>;
  updateCategory: (categoryId: number, name: string) => Promise<CategoryRecord>;
  listTags: () => Promise<TagRecord[]>;
  updateTag: (tagId: number, name: string) => Promise<TagRecord>;
  mergeTag: (sourceTagId: number, targetTagId: number) => Promise<TagRecord>;
}

interface CategoriesScreenProps {
  api?: CategoriesApi;
  language?: AppLanguage;
}

const defaultApi: CategoriesApi = {
  listCategories,
  updateCategory,
  listTags,
  updateTag,
  mergeTag,
};

export function CategoriesScreen({
  api = defaultApi,
  language = "english",
}: CategoriesScreenProps) {
  const isVietnamese = language === "vietnamese";
  const [categories, setCategories] = useState<CategoryRecord[]>([]);
  const [tags, setTags] = useState<TagRecord[]>([]);
  const [status, setStatus] = useState(
    isVietnamese ? "Đang tải taxonomy" : "Loading taxonomy",
  );

  useEffect(() => {
    let isCurrent = true;
    void Promise.all([api.listCategories(), api.listTags()])
      .then(([nextCategories, nextTags]) => {
        if (!isCurrent) {
          return;
        }
        setCategories(nextCategories);
        setTags(nextTags);
        setStatus(isVietnamese ? "Đã tải taxonomy" : "Taxonomy loaded");
      })
      .catch((error) => {
        if (isCurrent) {
          setStatus(error instanceof Error ? error.message : "Taxonomy unavailable");
        }
      });

    return () => {
      isCurrent = false;
    };
  }, [api, isVietnamese]);

  async function renameCategory(category: CategoryRecord) {
    const name = window.prompt("Category name", category.name);
    if (!name || name === category.name) {
      return;
    }
    const updated = await api.updateCategory(category.id, name);
    setCategories((current) =>
      current.map((record) => (record.id === updated.id ? updated : record)),
    );
  }

  async function renameTag(tag: TagRecord) {
    const name = window.prompt("Tag name", tag.name);
    if (!name || name === tag.name) {
      return;
    }
    const updated = await api.updateTag(tag.id, name);
    setTags((current) =>
      current.map((record) => (record.id === updated.id ? updated : record)),
    );
  }

  async function handleMerge(tag: TagRecord) {
    const rawId = window.prompt("Merge into tag id", "");
    if (!rawId) {
      return;
    }
    const targetId = Number(rawId);
    if (!Number.isFinite(targetId)) {
      return;
    }
    await api.mergeTag(tag.id, targetId);
    const nextTags = await api.listTags();
    setTags(nextTags);
  }

  return (
    <section className="mx-auto flex max-w-6xl flex-col gap-4">
      <div className="flex flex-col gap-3 border-b border-stone-300 pb-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <p className="text-xs font-semibold uppercase text-emerald-700">
            {isVietnamese ? "Tổ chức" : "Organization"}
          </p>
          <h3 className="mt-1 text-2xl font-semibold text-slate-950">
            Categories & Tags
          </h3>
        </div>
        <p className="text-sm font-semibold text-slate-700" role="status">
          {status}
        </p>
      </div>
      <div className="grid gap-4 xl:grid-cols-2">
        <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <h4 className="text-lg font-semibold text-slate-950">Categories</h4>
          <div className="mt-3 grid gap-2">
            {categories.map((category) => (
              <button
                className="flex items-center justify-between rounded-md border border-stone-200 bg-stone-50 px-3 py-2 text-left text-sm text-slate-900"
                key={category.id}
                onClick={() => void renameCategory(category)}
                type="button"
              >
                <span>{category.name}</span>
                <span className="text-slate-500">{category.videoCount}</span>
              </button>
            ))}
          </div>
        </section>
        <section className="rounded-md border border-stone-300 bg-white p-4 shadow-sm">
          <h4 className="text-lg font-semibold text-slate-950">Tags</h4>
          <div className="mt-3 grid gap-2">
            {tags.map((tag) => (
              <div
                className="flex items-center justify-between gap-2 rounded-md border border-stone-200 bg-stone-50 px-3 py-2"
                key={tag.id}
              >
                <button
                  className="min-w-0 flex-1 truncate text-left text-sm text-slate-900"
                  onClick={() => void renameTag(tag)}
                  type="button"
                >
                  {tag.name}
                </button>
                <button
                  className="h-9 rounded-md border border-stone-300 bg-white px-3 text-sm font-semibold text-slate-900"
                  onClick={() => void handleMerge(tag)}
                  type="button"
                >
                  Merge
                </button>
              </div>
            ))}
          </div>
        </section>
      </div>
    </section>
  );
}
