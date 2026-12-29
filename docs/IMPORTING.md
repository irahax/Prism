# Browser Data Import and Accounts

## Import wizard

Perism should have one guided import screen. The user selects a source browser, chooses the data categories, previews the result, and confirms the import. Nothing is imported silently.

The first compatibility target is these ten browsers:

1. Google Chrome
2. Mozilla Firefox
3. Microsoft Edge
4. Brave
5. Opera
6. Vivaldi
7. Safari
8. Chromium
9. LibreWolf
10. Zen Browser

This is a target list, not a claim that every data type is already supported. Each browser needs a versioned adapter and a platform-specific test matrix. Safari import is macOS-specific. Firefox-family and Chromium-family profiles use different storage formats and encryption arrangements.

## Data categories

The wizard should offer separate checkboxes for:

- Bookmarks and folders
- Browsing history
- Saved passwords
- Search engines
- Open tabs and session data, where the source format permits it
- Extension list (list only in the initial release; extensions are installed separately)

The wizard should show which categories are available before importing. If a browser does not expose a category through a supported method, the UI must say so rather than pretending the import succeeded.

Cookies and authenticated sessions are intentionally excluded from the initial import scope. They can transfer active login sessions and should not be copied as a convenience feature.

## Import formats

Support portable formats where practical:

- Bookmarks: Netscape Bookmark HTML
- Passwords: browser-supported CSV export, processed locally
- Other structured data: source-specific adapters with explicit schema versions

Password CSV files are plaintext. The UI must warn users, keep processing local, avoid logging imported values, and explain how to remove the exported file after import.

## Adapter model

Each importer should implement a common interface:

- Detect source and profile
- Report available categories
- Read source data without modifying the source browser
- Normalize data into Perism's internal schema
- Validate and deduplicate
- Show an import preview
- Commit only after explicit confirmation
- Return a report with imported, skipped, and failed item counts

Importing must be repeatable without creating duplicate bookmarks or logins.

## Password manager

The password manager is a local-first vault with:

- Encrypted storage
- OS-backed key protection
- Manual and automatic vault locking
- Password generation
- Search, tags, folders, and duplicate detection
- Autofill prompts and per-site controls
- Import and export with clear security warnings

The vault must not keep plaintext passwords in `perism.toml`, logs, crash reports, or ordinary SQLite tables.

## Perism Account

A Perism Account is optional and is different from a local browser profile.

- A local profile separates browsing data on one device.
- A Perism Account is used for optional synchronization between devices.
- The browser must remain usable without signing in.

Initial sync scope should be limited to settings, themes, bookmarks, and workspaces. History and passwords should be separate opt-ins. If password sync is introduced, it must be end-to-end encrypted with keys controlled by the user; the sync server must not be able to read the vault.

## Privacy rules

- No source browser is modified during import.
- No data is sent to a remote service during local import.
- The user chooses each data category.
- Passwords never appear in preview tables or diagnostic logs.
- The import report contains counts and source names, not secret values.
- Profile boundaries are preserved.
