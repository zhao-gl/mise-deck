#!/usr/bin/env python3
"""GitSync plan: discover repos on both platforms, create missing counterparts, emit matrix."""
import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request

GH_TOKEN = os.environ["GH_TOKEN"]
GITEE_TOKEN = os.environ["GITEE_TOKEN"]
GH_USER = os.environ.get("GH_USER", "zhao-gl")
GITEE_USER = os.environ.get("GITEE_USER", "zhaogl17")
GH_API = "https://api.github.com"
GITEE_API = "https://gitee.com/api/v5"


class ApiError(Exception):
    pass


def _request(req):
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw = r.read()
            return json.loads(raw) if raw else {}
    except urllib.error.HTTPError as e:
        raise ApiError("HTTP %s: %s" % (e.code, e.read().decode("utf-8", "replace")[:300]))
    except Exception as e:  # network errors etc.
        raise ApiError(repr(e))


def gh(method, path, body=None):
    headers = {
        "Authorization": "Bearer " + GH_TOKEN,
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "gitsync-plan",
    }
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    return _request(urllib.request.Request(GH_API + path, data=data, method=method, headers=headers))


def gitee(method, path, params=None, form=None):
    q = dict(params or {})
    q["access_token"] = GITEE_TOKEN
    url = GITEE_API + path + "?" + urllib.parse.urlencode(q)
    headers = {"User-Agent": "gitsync-plan"}
    data = None
    if form is not None:
        data = urllib.parse.urlencode(form).encode()
        headers["Content-Type"] = "application/x-www-form-urlencoded"
    return _request(urllib.request.Request(url, data=data, method=method, headers=headers))


def list_gh():
    repos = {}
    page = 1
    while True:
        items = gh("GET", "/user/repos?per_page=100&affiliation=owner&sort=full_name&page=%d" % page)
        for r in items:
            repos[r["name"]] = {"private": bool(r["private"]), "description": r.get("description") or ""}
        if len(items) < 100:
            break
        page += 1
    return repos


def list_gitee():
    repos = {}
    page = 1
    while True:
        items = gitee(
            "GET",
            "/user/repos",
            params={"visibility": "all", "sort": "full_name", "per_page": 100, "page": page},
        )
        if isinstance(items, dict):
            raise ApiError("Gitee list failed: %s" % json.dumps(items, ensure_ascii=False)[:300])
        for r in items:
            repos[r["name"]] = {"private": bool(r.get("private")), "description": r.get("description") or ""}
        if len(items) < 100:
            break
        page += 1
    return repos


def main():
    only = [x.strip() for x in os.environ.get("INPUT_REPOS", "").split(",") if x.strip()]
    gh_repos = list_gh()
    gt_repos = list_gitee()
    names = sorted(set(gh_repos) | set(gt_repos))
    if only:
        names = [n for n in names if n in only]

    summary = []
    errors = []
    sync_names = []
    for n in names:
        in_gh = n in gh_repos
        in_gt = n in gt_repos
        try:
            if in_gh and not in_gt:
                src = gh_repos[n]
                # Gitee API cannot create an empty public repo: create private first,
                # visibility is aligned by gitsync_visibility.py after the first mirror.
                gitee(
                    "POST",
                    "/user/repos",
                    form={
                        "name": n,
                        "description": src["description"],
                        "private": "true",
                        "auto_init": "false",
                    },
                )
                summary.append(
                    "- 新建 Gitee 仓库 `%s/%s`（初始 private，镜像后对齐为 %s）"
                    % (GITEE_USER, n, "private" if src["private"] else "public")
                )
            elif in_gt and not in_gh:
                src = gt_repos[n]
                gh(
                    "POST",
                    "/user/repos",
                    {
                        "name": n,
                        "description": src["description"],
                        "private": src["private"],
                        "auto_init": False,
                    },
                )
                summary.append(
                    "- 新建 GitHub 仓库 `%s/%s`（%s）"
                    % (GH_USER, n, "private" if src["private"] else "public")
                )
        except ApiError as e:
            msg = "%s: 创建对端仓库失败：%s" % (n, e)
            errors.append(msg)
            print("::warning::" + msg)
            continue  # do not mirror into a destination that failed to be created
        sync_names.append(n)

    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
        f.write("matrix=" + json.dumps({"name": sync_names}, ensure_ascii=False) + "\n")
        f.write("count=%d\n" % len(sync_names))

    lines = ["## GitSync 计划", "", "本轮参与同步仓库数：%d" % len(sync_names), ""]
    if summary:
        lines.append("### 新建仓库")
        lines += summary
        lines.append("")
    if errors:
        lines.append("### 失败")
        lines += ["- " + e for e in errors]
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
