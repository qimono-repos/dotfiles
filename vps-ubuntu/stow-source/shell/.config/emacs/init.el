;;; init.el --- Minimal Evil-mode configuration for the VPS -*- lexical-binding: t; -*-

;; Keep startup quiet (defense-in-depth with early-init.el) — no "For
;; information about GNU Emacs..." popup/splash.
(setq inhibit-startup-screen t
      inhibit-startup-message t
      inhibit-startup-echo-area-message user-login-name
      initial-scratch-message nil
      ring-bell-function #'ignore
      use-dialog-box nil
      make-backup-files t
      backup-directory-alist `(("." . ,(expand-file-name "~/.cache/emacs/backups/")))
      auto-save-file-name-transforms `((".*" ,(expand-file-name "~/.cache/emacs/autosave/") t)))

;; Evil is installed from Ubuntu's elpa-evil package (see install-emacs-evil.sh).
;; Detect the versioned elpa-src dir so Guix Emacs can load it too; degrade
;; gracefully when Evil is not installed.
(let ((evil-root "/usr/share/emacs/site-lisp/elpa-src"))
  (when (file-directory-p evil-root)
    (dolist (entry (directory-files evil-root t "^evil-[0-9]"))
      (when (file-directory-p entry)
        (add-to-list 'load-path entry)))))
(require 'evil nil 'noerror)
(when (fboundp 'evil-mode) (evil-mode 1))

(when (not (display-graphic-p))
  (xterm-mouse-mode 1))

;;; init.el ends here
