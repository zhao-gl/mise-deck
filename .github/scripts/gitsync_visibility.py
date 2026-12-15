#!/usr/bin/env python3
"""Align destination repository visibility with the source repository after a mirror push."""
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
        if DIRECTION == "gh2gitee":
            src_private = bool(gh("GET", "/repos/%s/%s" % (GH_USER, REPO))["private"])
            dst = gitee("GET", "/repos/%s/%s" % (GITEE_USER, REPO))
            dst_private = bool(dst.get("private"))
            if src_private != dst_private:
                gitee(
                    "PATCH",
                    "/repos/%s/%s" % (GITEE_USER, REPO),
                    form={"name": REPO, "private": "true" if src_private else "false"},
                )
                print("%s: Gitee visibility -> %s (aligned with GitHub)" % (REPO, "private" if src_private else "public"))
            else:
                print("%s: visibility already aligned (%s)" % (REPO, "private" if src_private else "public"))
        elif DIRECTION == "gitee2gh":
            src_private = bool(gitee("GET", "/repos/%s/%s" % (GITEE_USER, REPO)).get("private"))
            dst_private = bool(gh("GET", "/repos/%s/%s" % (GH_USER, REPO))["private"])
            if src_private != dst_private:
                gh("PATCH", "/repos/%s/%s" % (GH_USER, REPO), {"private": src_private})
                print("%s: GitHub visibility -> %s (aligned with Gitee)" % (REPO, "private" if src_private else "public"))
            else:
                print("%s: visibility already aligned (%s)" % (REPO, "private" if src_private else "public"))
        else:
            print("%s: nothing to do for direction=%s" % (REPO, DIRECTION))
    except ApiError as e:
        # Visibility alignment is best-effort: do not fail the sync job.
        print("::warning::%s: 对齐可见性失败（不影响代码同步）：%s" % (REPO, e))
        sys.exit(0)


if __name__ == "__main__":
    main()
