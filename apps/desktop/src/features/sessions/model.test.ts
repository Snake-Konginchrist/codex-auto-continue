import type { SessionOverview, Task } from "@cac/shared";
import { describe, expect, it } from "vitest";

import { buildRows, groupByProject, matchesFilter, matchesSearch, projectName } from "./model";

function session(id: string, cwd: string, failed = false): SessionOverview {
  return {
    summary: { id, title: `Title ${id}`, cwd, origin: "", updated_at: "" },
    failure: failed ? "quota_exhausted" : null,
    goal_status: null,
    watched: false,
  };
}

const task = (id: string) => ({ session_id: id, title: id, cwd: "/w/old", failure: null }) as Task;

describe("projectName", () => {
  it("支持不同系统的路径", () => {
    expect(projectName("/Users/me/shop/")).toBe("shop");
    expect(projectName("C:\\code\\shop")).toBe("shop");
    expect(projectName("")).toBe("/");
  });
});

describe("buildRows", () => {
  it("关联任务，并保留不在最近列表中的任务", () => {
    const rows = buildRows([session("a", "/w/x")], [task("a"), task("b")]);
    expect(rows.map((row) => row.id)).toEqual(["a", "b"]);
    expect(rows.every((row) => row.task !== null)).toBe(true);
  });
});

describe("筛选与分组", () => {
  const rows = buildRows(
    [session("a", "/w/x", true), session("b", "/w/y"), session("c", "/w/x")],
    [task("b")],
  );

  it("按条件筛选", () => {
    const ids = (filter: "interrupted" | "watching" | "all") =>
      rows.filter((row) => matchesFilter(row, filter)).map((row) => row.id);
    expect(ids("interrupted")).toEqual(["a"]);
    expect(ids("watching")).toEqual(["b"]);
    expect(ids("all")).toHaveLength(3);
  });

  it("搜索时忽略大小写", () => {
    expect(rows.filter((row) => matchesSearch(row, " title B "))).toHaveLength(1);
  });

  it("同一项目归为一组", () => {
    expect(groupByProject(rows).map(([name, group]) => [name, group.length])).toEqual([
      ["x", 2],
      ["y", 1],
    ]);
  });
});
