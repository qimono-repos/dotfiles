# scripts/new-repo: every repository is born on `trunk`

Use this for every new Qimono (TM) repository. It makes the folder, the first
commit and the GitHub repository, then checks that GitHub really opens it on
`trunk`, and that it deletes a branch once its pull request is merged. If either
is not true, the script stops with an error.

## Once per machine

```sh
bb scripts/new-repo/new-repo.clj --setup
```

From then on, every plain `git init` on that machine starts on `trunk` too.
Do the same once on GitHub, for repositories made in the browser:
<https://github.com/settings/repositories>, "Repository default branch", `trunk`.

## Create a repository

```sh
bb scripts/new-repo/new-repo.clj my-project --public --description "What it is"
```

| Option | Meaning |
|---|---|
| `--public` or `--private` | you must choose one |
| `--description TEXT` | one sentence, used on GitHub and in the files |
| `--dir PATH` | parent folder (default: the current folder) |
| `--local` | no GitHub, only the folder and the first commit |
| `--dry-run` | show the plan, change nothing |

It needs `git`, [Babashka](https://babashka.org) (`bb`) and, unless you use
`--local`, the GitHub command line signed in (`gh auth login`). The push goes
over SSH, because of policy P3.

## What you get

`README.md`, `AGENTS.md`, a one-line `CLAUDE.md` and a `wiki/` with its three
files, as FUNDAMENTO P11 and P12 ask. Add a `LICENSE` and the mascot yourself.
Pick the name with the naming game (P5) first: the script does not judge names.

## Without Babashka

```sh
git init --initial-branch=trunk my-project && cd my-project
# add your files, then:
git add --all && git commit -m "First commit, born on trunk"
gh repo create qimono-repos/my-project --public
git remote add origin git@github.com:qimono-repos/my-project.git
git push -u origin trunk
gh api repos/qimono-repos/my-project --jq .default_branch   # must say trunk
gh repo edit qimono-repos/my-project --delete-branch-on-merge
```

The branch you push first to an empty repository becomes its default. That is
why the order matters: never let GitHub add a README or a licence for you, since
that creates the first branch with GitHub's own default name.
