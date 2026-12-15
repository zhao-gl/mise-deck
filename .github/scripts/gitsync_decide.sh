#!/usr/bin/env bash
# Decide sync direction for a single repo.
# Required env: REPO, GH_TOKEN, GITEE_TOKEN, GITHUB_OUTPUT
# Optional env: FORCE_DIRECTION (auto | gh2gitee | gitee2gh)
set -u

repo="${REPO:?REPO is required}"
force="${FORCE_DIRECTION:-auto}"
gh_url="https://github.com/zhao-gl/${repo}.git"
gt_url="https://gitee.com/zhaogl17/${repo}.git"

emit() {
  {
    echo "direction=$1"
    echo "reason=$2"
  } >> "$GITHUB_OUTPUT"
}

clone_both_failed=""
if [ -n "$force" ] && [ "$force" != "auto" ]; then
  emit "$force" "手动指定方向（workflow_dispatch direction=$force）"
  exit 0
fi

if ! gh_raw=$(git ls-remote "$gh_url" 2>/dev/null); then
  emit "error" "git ls-remote GitHub 失败（网络或认证问题）"
  exit 0
fi
if ! gt_raw=$(git ls-remote "$gt_url" 2>/dev/null); then
  emit "error" "git ls-remote Gitee 失败（网络或认证问题）"
  exit 0
fi

gh_refs=$(printf '%s\n' "$gh_raw" | awk 'NF{print $1" "$2}' | sort)
gt_refs=$(printf '%s\n' "$gt_raw" | awk 'NF{print $1" "$2}' | sort)

if [ "$gh_refs" = "$gt_refs" ]; then
  emit "none" "两端 refs 完全一致"
  exit 0
fi
if [ -z "$gh_refs" ]; then
  emit "gitee2gh" "GitHub 侧为空仓库，从 Gitee 初始化"
  exit 0
fi
if [ -z "$gt_refs" ]; then
  emit "gh2gitee" "Gitee 侧为空仓库，从 GitHub 初始化"
  exit 0
fi

gh_head=$(printf '%s\n' "$gh_refs" | awk '$2=="HEAD"{print $1}')
gt_head=$(printf '%s\n' "$gt_refs" | awk '$2=="HEAD"{print $1}')
if [ -z "$gh_head" ]; then
  gh_head=$(printf '%s\n' "$gh_refs" | awk '$2=="refs/heads/main"{print $1}')
fi
if [ -z "$gt_head" ]; then
  gt_head=$(printf '%s\n' "$gt_refs" | awk '$2=="refs/heads/main"{print $1}')
fi

if [ "$gh_head" = "$gt_head" ]; then
  gh_names=$(printf '%s\n' "$gh_refs" | awk '$2!="HEAD"{print $2}' | sort)
  gt_names=$(printf '%s\n' "$gt_refs" | awk '$2!="HEAD"{print $2}' | sort)
  gh_only=$(comm -23 <(printf '%s\n' "$gh_names") <(printf '%s\n' "$gt_names") | tr '\n' ' ')
  gt_only=$(comm -13 <(printf '%s\n' "$gh_names") <(printf '%s\n' "$gt_names") | tr '\n' ' ')
  if [ -n "${gh_only// /}" ] && [ -z "${gt_only// /}" ]; then
    emit "gh2gitee" "默认分支一致，仅 GitHub 多出 refs：${gh_only}"
  elif [ -n "${gt_only// /}" ] && [ -z "${gh_only// /}" ]; then
    emit "gitee2gh" "默认分支一致，仅 Gitee 多出 refs：${gt_only}"
  else
    emit "conflict" "默认分支一致但 refs 分叉（GitHub 独有：${gh_only:-无}；Gitee 独有：${gt_only:-无}）"
  fi
  exit 0
fi

rm -rf .sync-gh.git .sync-gt.git
if ! git clone -q --bare "$gh_url" .sync-gh.git 2>/dev/null; then
  emit "error" "clone GitHub 仓库失败"
  exit 0
fi
if ! git clone -q --bare "$gt_url" .sync-gt.git 2>/dev/null; then
  emit "error" "clone Gitee 仓库失败"
  exit 0
fi

if git --git-dir=.sync-gh.git cat-file -e "${gt_head}^{commit}" 2>/dev/null \
  && git --git-dir=.sync-gh.git merge-base --is-ancestor "$gt_head" "$gh_head" 2>/dev/null; then
  emit "gh2gitee" "GitHub 领先：Gitee 当前提交是 GitHub 当前提交的祖先"
elif git --git-dir=.sync-gt.git cat-file -e "${gh_head}^{commit}" 2>/dev/null \
  && git --git-dir=.sync-gt.git merge-base --is-ancestor "$gh_head" "$gt_head" 2>/dev/null; then
  emit "gitee2gh" "Gitee 领先：GitHub 当前提交是 Gitee 当前提交的祖先"
else
  emit "conflict" "两端默认分支已分叉（各自有新提交），未自动同步；请手动合并，或用 workflow_dispatch 指定 direction 强制覆盖"
fi
