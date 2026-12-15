#!/usr/bin/env python3
"""Align destination repository settings (visibility, default branch) with the source repo after a mirror push."""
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
REPO = os.environ["REPO"]
DIRECTION = os.environ["DIRECTION"]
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
    except Exception as e:
        raise ApiError(repr(e))


def gh(method, path, body=None):
    headers = {
        "Authorization": "Bearer " + GH_TOKEN,
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "gitsync-visibility",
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
    headers = {"User-Agent": "gitsync-visibility"}
    data = None
    if form is not None:
        data = urllib.parse.urlencode(form).encode()
        headers["Content-Type"] = "application/x-www-form-urlencoded"
    return _request(urllib.request.Request(url, data=data, method=method, headers=headers))


def main():
    try:
        gh_repo = gh("GET", "/repos/%s/%s" % (GH_USER, REPO))
        gt_repo = gitee("GET", "/repos/%s/%s" % (GITEE_USER, REPO))
        gh_private = bool(gh_repo.get("private"))
        gt_private = bool(gt_repo.get("private"))
        gh_default = gh_repo.get("default_branch")
        gt_default = gt_repo.get("default_branch")

        if DIRECTION == "gh2gitee":
            src_private, dst_private = gh_private, gt_private
            src_default, dst_default = gh_default, gt_default
        elif DIRECTION == "gitee2gh":
            src_private, dst_private = gt_private, gh_private
            src_default, dst_default = gt_default, gh_default
        else:
            print("%s: nothing to do for direction=%s" % (REPO, DIRECTION))
            return

        # 1) visibility
        if src_private != dst_private:
            want = "private" if src_private else "public"
            if DIRECTION == "gh2gitee":
                gitee(
                    "PATCH",
                    "/repos/%s/%s" % (GITEE_USER, REPO),
                    form={"name": REPO, "private": "true" if src_private else "false"},
                )
            else:
                gh("PATCH", "/repos/%s/%s" % (GH_USER, REPO), {"private": src_private})
            print("%s: visibility %s -> %s (aligned with source)" % (REPO, "private" if dst_private else "public", want))
        else:
            print("%s: visibility already aligned (%s)" % (REPO, "private" if src_private else "public"))

        # 2) default branch
        if src_default and dst_default and src_default != dst_default:
            if DIRECTION == "gh2gitee":
                gitee(
                    "PATCH",
                    "/repos/%s/%s" % (GITEE_USER, REPO),
                    form={"name": REPO, "default_branch": src_default},
                )
            else:
                gh("PATCH", "/repos/%s/%s" % (GH_USER, REPO), {"default_branch": src_default})
            print("%s: default branch %s -> %s (aligned with source)" % (REPO, dst_default, src_default))
        else:
            print("%s: default branch already aligned (%s)" % (REPO, src_default))
    except ApiError as e:
        # Settings alignment is best-effort: do not fail the sync job.
        print("::warning::%s: 对齐仓库设置失败（不影响代码同步）：%s" % (REPO, e))
        sys.exit(0)


if __name__ == "__main__":
    main()
