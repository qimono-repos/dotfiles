;;; early-init.el --- early startup (no popups) -*- lexical-binding: t; -*-

;; Prevent the startup/welcome screen and scratch echo so Emacs opens quietly.
(setq inhibit-startup-screen t
      inhibit-startup-message t
      inhibit-startup-echo-area-message user-login-name
      initial-scratch-message nil)

;; No UI chrome noise on a headless VPS terminal.
(when (fboundp 'menu-bar-mode) (menu-bar-mode -1))
(when (fboundp 'tool-bar-mode) (tool-bar-mode -1))
(when (fboundp 'scroll-bar-mode) (scroll-bar-mode -1))
