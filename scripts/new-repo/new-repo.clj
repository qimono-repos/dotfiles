;; new-repo.clj: create a Qimono (TM) repository that is born on trunk.
;;
;;   bb scripts/new-repo/new-repo.clj NAME --public|--private [options]
;;   bb scripts/new-repo/new-repo.clj --setup      once per machine
;;
;; Clojure, run with Babashka (FUNDAMENTO P1), so one file serves Linux, macOS
;; and Windows. It only uses clojure.core, clojure.string, clojure.java.io and
;; clojure.java.shell, so plain Clojure runs it too.

(ns new-repo
  (:require [clojure.java.io :as io]
            [clojure.java.shell :refer [sh]]
            [clojure.string :as str]))

(def branch "trunk")

(def usage
  "Create a Qimono (TM) repository whose default branch is trunk.

Usage:
  bb new-repo.clj NAME --public|--private [options]
  bb new-repo.clj --setup

Options:
  --description TEXT  one sentence: what the repository is
  --dir PATH          parent folder (default: the current folder)
  --owner NAME        GitHub owner (default: qimono-repos)
  --local             create the folder and first commit only, no GitHub
  --dry-run           print the plan, change nothing
  --setup             make trunk the branch of every 'git init' on this machine
  --help              show this text")

(defn die [& msg]
  (binding [*out* *err*] (println (str "error: " (str/join " " msg))))
  (System/exit 1))

(defn try-run [dir & cmd]
  (try (apply sh (concat cmd [:dir dir]))
       (catch java.io.IOException _
         {:exit 127 :out "" :err (str (first cmd) " is not installed")})))

(defn run [dir & cmd]
  (let [{:keys [exit out err]} (apply try-run dir cmd)]
    (when-not (zero? exit)
      (die (str/join " " cmd) "failed:" (str/trim (str err out))))
    (str/trim out)))

(defn parse [args]
  (loop [[a & more] args, o {:owner "qimono-repos" :dir "."}]
    (let [value #(if (or (nil? (first more)) (str/starts-with? (first more) "--"))
                   (die a "needs a value")
                   (first more))]
      (case a
        nil o
        "--public"      (recur more (update o :visibility (fnil conj #{}) "public"))
        "--private"     (recur more (update o :visibility (fnil conj #{}) "private"))
        "--local"       (recur more (assoc o :local true))
        "--dry-run"     (recur more (assoc o :dry-run true))
        "--setup"       (recur more (assoc o :setup true))
        "--help"        (recur more (assoc o :help true))
        "--description" (recur (rest more) (assoc o :description (value)))
        "--dir"         (recur (rest more) (assoc o :dir (value)))
        "--owner"       (recur (rest more) (assoc o :owner (value)))
        (cond
          (str/starts-with? a "-") (die "unknown option" a)
          (:name o)                (die "only one name, got" (:name o) "and" a)
          :else                    (recur more (assoc o :name a)))))))

(defn files [{:keys [name description]}]
  (let [title (str/upper-case name)
        about (or description "One sentence that says what this repository is.")]
    {"README.md"
     (str "# " title " by Qimono (TM)\n\n" about "\n\n"
          "Agents start at [AGENTS.md](AGENTS.md), then the [wiki](wiki/index.md).\n\n"
          "Default branch: `trunk`.\n")

     "AGENTS.md"
     (str "# AGENTS.md\n\n" about "\n\n"
          "> **Branch: `trunk`.** This repository has no `main` and no `master`.\n\n"
          "## Qimono (TM) rules\n\n"
          "This repository follows [FUNDAMENTO](https://github.com/qimono-repos/fundamento),\n"
          "the policies of Qimono (TM). Read its `AGENTS.md` first.\n"
          "If the human says \"TS\" or \"troubleshooting\", follow policy P10 at once.\n"
          "Project knowledge: [wiki/index.md](wiki/index.md).\n"
          "Work is tracked in Linear, team QIM, project " title " (policy P13).\n")

     "CLAUDE.md" "Follow [AGENTS.md](AGENTS.md).\n"

     "wiki/README.md"
     (str "# The " title " wiki\n\n"
          "What we know about " title ", written for agents and people (FUNDAMENTO P12).\n"
          "Start at the [index](index.md).\n")

     "wiki/index.md"
     (str "# Index\n\nEvery page, one line each.\n\n"
          "- [README](../README.md): what " title " is\n- [Log](log.md): what changed and when\n")

     "wiki/log.md"
     (str "# Log\n\n## [" (java.time.LocalDate/now (java.time.ZoneId/of "America/Paramaribo"))
          "] add | Repository created on trunk\n")}))

(defn setup []
  (let [before (str/trim (:out (try-run "." "git" "config" "--global" "init.defaultBranch")))]
    (run "." "git" "config" "--global" "init.defaultBranch" branch)
    (println "init.defaultBranch:" (if (str/blank? before) "(not set)" before) "->" branch)
    (println "Do it once on GitHub too: https://github.com/settings/repositories")))

(defn check-new! [{:keys [name visibility local owner]} ^java.io.File root]
  (cond
    (nil? name)
    (die "give the repository a name. Try --help")
    (not (re-matches #"[A-Za-z0-9][A-Za-z0-9._-]*" name))
    (die "bad name" (str name ":") "use letters, digits, dot, dash and underscore")
    (.exists root)
    (die (str root) "already exists")
    (and (not local) (not= 1 (count visibility)))
    (die "choose exactly one of --public or --private"))
  (run "." "git" "--version")
  (when-not local
    (run "." "gh" "auth" "status")
    (when (zero? (:exit (try-run "." "gh" "repo" "view" (str owner "/" name))))
      (die (str owner "/" name) "already exists on GitHub"))))

(defn create-local! [o ^java.io.File root]
  (doseq [[path text] (files o)]
    (let [f (io/file root path)]
      (io/make-parents f)
      (spit f text)))
  (let [dir (str root)]
    (run dir "git" "init" "--quiet" (str "--initial-branch=" branch))
    (run dir "git" "add" "--all")
    (run dir "git" "commit" "--quiet" "--message" "First commit, born on trunk")))

(defn default-branch [slug]
  (run "." "gh" "api" (str "repos/" slug) "--jq" ".default_branch"))

(defn publish! [{:keys [owner name visibility description]} ^java.io.File root]
  (let [slug (str owner "/" name)
        dir  (str root)]
    (apply run "." "gh" "repo" "create" slug (str "--" (first visibility))
           (when description ["--description" description]))
    ;; SSH only: HTTPS cannot be pinned to post-quantum key exchange (P3).
    (run dir "git" "remote" "add" "origin" (str "git@github.com:" slug ".git"))
    (run dir "git" "push" "--quiet" "--set-upstream" "origin" branch)
    (when-not (= branch (default-branch slug))
      (run "." "gh" "repo" "edit" slug "--default-branch" branch))
    (let [actual (default-branch slug)]
      (when-not (= branch actual)
        (die slug "opens on" actual "and not on" branch)))
    ;; A merged branch has done its job: GitHub deletes it (FUNDAMENTO, all repositories).
    (run "." "gh" "repo" "edit" slug "--delete-branch-on-merge")
    (when-not (= "true" (run "." "gh" "api" (str "repos/" slug) "--jq" ".delete_branch_on_merge"))
      (die slug "does not delete merged branches"))
    (println (str "Created https://github.com/" slug " with default branch " branch))))

(defn -main [args]
  (let [{:keys [help dry-run local dir name owner visibility] :as o} (parse args)]
    (cond
      help      (println usage)
      (:setup o) (setup)
      :else
      (let [root (io/file dir (or name ""))]
        (check-new! o root)
        (if dry-run
          (do (println "Would create" (str root) "on" branch "with:")
              (doseq [p (sort (keys (files o)))] (println " " p))
              (when-not local
                (println "Would create" (first visibility) (str "https://github.com/" owner "/" name))))
          (do (create-local! o root)
              (println "Created" (str root) "on" branch)
              (when-not local (publish! o root))))))
    (flush)
    (shutdown-agents)))

(-main *command-line-args*)
