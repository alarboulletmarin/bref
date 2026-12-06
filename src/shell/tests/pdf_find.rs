//! The vault search reads the vault's PDFs: their matches come after the notes with their page, open the PDF,
//! and are never replaced. Their text is cached outside the vault; without poppler, it is said once.
//! A link to a page of a PDF opens the PDF, not a heading.

use super::*;
use crate::platform::pdftext;
use gpui::Entity;

type Cx = gpui::VisualTestContext;

fn rows(shell: &Entity<Shell>, cx: &mut Cx) -> Vec<String> {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    shell.read_with(cx, |s, _| s.vault_rows())
}

/// The text `pdftotext` would give for `pdf`, put where the app caches it: the journey needs no poppler.
fn cache(pdf: &Path, text: &str) {
    let path = pdftext::cached_path(pdf, pdftext::stamp(pdf).unwrap()).unwrap();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn toasts_with(shell: &Entity<Shell>, cx: &mut Cx, part: &str) -> usize {
    shell.read_with(cx, |s, _| s.toasts.iter().filter(|t| t.text.contains(part)).count())
}

fn click(cx: &mut Cx, name: &str) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let at = cx.debug_bounds(leak(name.to_string())).unwrap_or_else(|| panic!("{name}")).center();
    cx.simulate_click(at, gpui::Modifiers::none());
    cx.run_until_parked();
}

/// The selected row of the vault search.
fn selected(shell: &Entity<Shell>, cx: &mut Cx) -> usize {
    cx.run_until_parked();
    shell.read_with(cx, |s, cx| s.vault_state(cx).map_or(usize::MAX, |state| state.4))
}

#[gpui::test]
fn the_vault_search_reads_pdfs(cx: &mut TestAppContext) {
    let (root, shell, cx, _config) = start(cx, "pdf-find");
    fs::write(root.join("Notes.md"), "# Notes\n\nun zèbre\n").unwrap();
    fs::write(root.join("Article.pdf"), "%PDF-1.4 stand-in").unwrap();
    cache(&root.join("Article.pdf"), "Introduction\n\u{c}La page deux parle\nd'un zèbre.\n\u{c}Un autre zèbre en page trois.\n\u{c}");
    // Read from the cache only: no program is ever run.
    shell.update(cx, |s, cx| {
        s.pdfs.program = "bref-no-such-program".into();
        s.rescan(&root, cx);
        s.open_note(&root.join("Notes.md"), cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("zèbre");
    // The note first, then the PDFs under their title, each match with its page.
    assert_eq!(rows(&shell, cx), ["note Notes", "hit 3", "pdfs", "note Article.pdf", "hit p. 2", "hit p. 3"]);
    assert!(shell.read_with(cx, |s, _| s.toasts.is_empty()), "nothing to say: the cache answered");
    // The title over the PDFs is no stop for the keys: down from the note's match goes to the PDF, up comes back.
    assert_eq!(selected(&shell, cx), 0);
    cx.simulate_keystrokes("down");
    assert_eq!(selected(&shell, cx), 1);
    cx.simulate_keystrokes("down");
    assert_eq!(selected(&shell, cx), 3, "the title is stepped over");
    cx.simulate_keystrokes("up");
    assert_eq!(selected(&shell, cx), 1, "and over again on the way back");
    // Enter on the PDF's match: the PDF opens in the system's application, the note stays.
    cx.simulate_keystrokes("down down enter");
    let (opened, path) = shell.read_with(cx, |s, _| (s.opened.clone(), s.pane().path.clone()));
    assert_eq!((opened, path), (vec![root.join("Article.pdf")], Some(root.join("Notes.md"))));
    // Replace: the note only, and the count says what is left in the PDFs, in the plural.
    cx.simulate_keystrokes("secondary-shift-f secondary-r");
    cx.simulate_input("okapi");
    cx.simulate_keystrokes("secondary-enter");
    let title = shell.read_with(cx, |s, cx| s.palette.as_ref().map(|p| p.read(cx).question().unwrap_or_default().to_string()));
    assert!(title.as_deref().is_some_and(|t| t.contains("· 2 passages dans des PDF ne sont pas remplacés")), "{title:?}");
    cx.simulate_keystrokes("enter");
    assert_eq!(fs::read_to_string(root.join("Notes.md")).unwrap(), "# Notes\n\nun okapi\n");
    assert_eq!(fs::read_to_string(root.join("Article.pdf")).unwrap(), "%PDF-1.4 stand-in");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Article.pdf", "hit p. 2", "hit p. 3"]);
    // Only PDFs match, one set aside: nothing replaced, and said why, in the singular.
    click(cx, "vault-dismiss-3");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Article.pdf", "hit p. 2"]);
    cx.simulate_keystrokes("secondary-shift-f secondary-enter");
    assert!(shell.read_with(cx, |s, _| s.palette.is_none() && s.told(Tone::Info, "· 1 passage dans des PDF n'est pas remplacé")));
    // Another search where only PDFs match: the selection starts on the PDF, not on the title over it.
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("page");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Article.pdf", "hit p. 2", "hit p. 3"]);
    assert_eq!(selected(&shell, cx), 1);
    cx.simulate_keystrokes("up");
    assert_eq!(selected(&shell, cx), 1, "nothing above the PDF to go to");
    // A PDF gone before the scan: said as a PDF, nothing opens.
    fs::remove_file(root.join("Article.pdf")).unwrap();
    cx.simulate_keystrokes("down enter");
    assert!(shell.read_with(cx, |s, _| s.told(Tone::Failed, "Ce PDF n'est plus là")));
    assert_eq!(shell.read_with(cx, |s, _| s.opened.len()), 1);
    // After the scan, it leaves the results.
    watch(cx);
    assert!(rows(&shell, cx).is_empty());
    // Nothing of the search was written in the vault but the replaced note.
    let mut names: Vec<_> = fs::read_dir(&root).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect();
    names.sort();
    assert_eq!(names, ["Notes.md"]);
}

/// The page of a match has a column of its own width: the excerpts of a PDF start at the same place from
/// page 2 to page 120.
#[gpui::test]
fn page_numbers_keep_the_excerpts_aligned(cx: &mut TestAppContext) {
    let (root, shell, cx, _config) = start(cx, "pdf-find-pages");
    fs::write(root.join("Livre.pdf"), "%PDF").unwrap();
    let mut text = String::from("début\n\u{c}un zèbre\n\u{c}");
    for _ in 3..120 {
        text += "rien\n\u{c}";
    }
    text += "encore un zèbre\n\u{c}";
    cache(&root.join("Livre.pdf"), &text);
    shell.update(cx, |s, cx| {
        s.pdfs.program = "bref-no-such-program".into();
        s.rescan(&root, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("zèbre");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Livre.pdf", "hit p. 2", "hit p. 120"]);
    let column = |cx: &mut Cx, i: usize| cx.debug_bounds(leak(format!("vault-line-{i}"))).unwrap_or_else(|| panic!("row {i}"));
    let (two, hundred) = (column(cx, 2), column(cx, 3));
    assert_eq!((two.left(), two.size.width), (hundred.left(), hundred.size.width));
    let ui = shell.read_with(cx, |s, _| s.theme.ui);
    assert!((f32::from(two.size.width) - 40. * ui).abs() < 0.5, "{two:?}");
}

/// A PDF that arrives while the PDFs are being compared with the disk is not missed: the vault changed after
/// that comparison began, so another one follows.
#[gpui::test]
fn a_pdf_added_while_comparing_is_not_missed(cx: &mut TestAppContext) {
    let (root, shell, cx, _config) = start(cx, "pdf-find-race");
    fs::write(root.join("Un.pdf"), "%PDF un").unwrap();
    cache(&root.join("Un.pdf"), "un zèbre\n\u{c}");
    shell.update(cx, |s, cx| {
        s.pdfs.program = "bref-no-such-program".into();
        s.rescan(&root, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("zèbre");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Un.pdf", "hit p. 1"]);
    // A comparison starts from the files known; the vault is reread, with a new PDF, before it ends.
    fs::write(root.join("Deux.pdf"), "%PDF deux").unwrap();
    cache(&root.join("Deux.pdf"), "deux zèbres\n\u{c}");
    shell.update(cx, |s, cx| {
        s.pdfs.stale();
        s.read_pdfs(cx);
        s.rescan(&root, cx);
    });
    assert_eq!(rows(&shell, cx), ["pdfs", "note Deux.pdf", "hit p. 1", "note Un.pdf", "hit p. 1"]);
}

/// No poppler: said once, however many PDFs; the notes are still searched.
#[gpui::test]
fn without_poppler_it_is_said_once(cx: &mut TestAppContext) {
    let (root, shell, cx, _config) = start(cx, "pdf-find-missing");
    fs::write(root.join("Notes.md"), "# Notes\n\nmot\n").unwrap();
    fs::write(root.join("Un.pdf"), "%PDF").unwrap();
    fs::write(root.join("Deux.pdf"), "%PDF").unwrap();
    shell.update(cx, |s, cx| {
        s.pdfs.program = "bref-no-such-program".into();
        s.rescan(&root, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("mot");
    assert_eq!(rows(&shell, cx), ["note Notes", "hit 3"]);
    assert_eq!(toasts_with(&shell, cx, "poppler"), 1);
    // Another PDF, another search: nothing more is said.
    fs::write(root.join("Trois.pdf"), "%PDF").unwrap();
    watch(cx);
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("mo");
    assert_eq!(rows(&shell, cx), ["note Notes", "hit 3"]);
    // The first message has had its time; no second one came.
    assert_eq!(toasts_with(&shell, cx, "poppler"), 0);
}

/// With the program: each PDF is read once, in the background, then from the cache; a changed PDF is read again.
#[cfg(unix)]
#[gpui::test]
fn pdfs_are_read_once_and_again_when_changed(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;
    let (root, shell, cx, _config) = start(cx, "pdf-find-read");
    // A stand-in for pdftotext, outside the vault: prints the PDF's own bytes as its text, and counts its runs.
    let bin = TempDir::new("pdf-find-bin");
    let (program, runs) = (bin.join("pdftotext"), bin.join("runs"));
    fs::write(&program, format!("#!/bin/sh\necho run >> '{}'\ncat \"$4\"\n", runs.display())).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(root.join("Livre.pdf"), "un zèbre\n").unwrap();
    shell.update(cx, |s, cx| {
        s.pdfs.program = program.clone().into();
        s.rescan(&root, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("secondary-shift-f");
    cx.simulate_input("zèbre");
    assert_eq!(rows(&shell, cx), ["pdfs", "note Livre.pdf", "hit p. 1"]);
    let count = || fs::read_to_string(&runs).map_or(0, |r| r.lines().count());
    assert_eq!(count(), 1);
    // Searched again, the vault rescanned: not read again.
    cx.simulate_input("s");
    watch(cx);
    assert_eq!(count(), 1);
    // Rewritten: read again, its new text found.
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(root.join("Livre.pdf"), "deux zèbres, plus long\n").unwrap();
    watch(cx);
    assert_eq!(rows(&shell, cx), ["pdfs", "note Livre.pdf", "hit p. 1"]);
    assert_eq!(count(), 2);
}

/// `[[Article.pdf#page=2]]` opens the PDF: `page=2` is not read as a heading of the note.
#[gpui::test]
fn a_link_to_a_page_opens_the_pdf(cx: &mut TestAppContext) {
    let (root, shell, cx, _config) = start(cx, "pdf-page-link");
    fs::write(root.join("Article.pdf"), "%PDF").unwrap();
    fs::write(root.join("Lecture.md"), "# Lecture\n\nvoir [[Article.pdf#page=2]]\n\n## page=2\n").unwrap();
    shell.update(cx, |s, cx| {
        s.rescan(&root, cx);
        s.open_note(&root.join("Lecture.md"), cx);
    });
    cx.run_until_parked();
    let target = crate::logic::embed::link_target("Article.pdf#page=2").unwrap();
    let before = shell.read_with(cx, |s, cx| s.pane().editor.read(cx).caret());
    shell.update_in(cx, |s, window, cx| s.open_at(&target, false, window, cx));
    cx.run_until_parked();
    let (opened, path, cursor, notes) = shell.read_with(cx, |s, cx| (s.opened.clone(), s.pane().path.clone(), s.pane().editor.read(cx).caret(), s.notes.len()));
    assert_eq!(opened, [root.join("Article.pdf")]);
    assert_eq!((path, cursor, notes), (Some(root.join("Lecture.md")), before, 1), "no jump to the heading, no note made");
}
