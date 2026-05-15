# Accessibility Test Sites

Reference list of pages designed or suitable for testing accessibility scanners and browser automation tools (e.g. ax_browse, axe-core).

---

## Deque University — MarsCommuter Demo

**URL**: https://dequeuniversity.com/demo/mars/  
**Notes page**: https://dequeuniversity.com/demo/mars/notes

Purpose-built by Deque (makers of axe-core) to test accessibility scanners against a realistic travel booking app. The most widely used demo in the accessibility tooling ecosystem.

**Intentional violations include:**
- Missing form labels
- Low color contrast
- Images without alt text
- Keyboard traps
- Missing ARIA landmarks
- Auto-playing media without controls

**Expected results:** High violation count across WCAG 2.1 A and AA criteria. Deque publishes the full list of known issues at the notes URL above, making it easy to verify scanner output against ground truth.

---

## Deque University — Demo Hub

**URL**: https://dequeuniversity.com/demo/

Collection of Deque demo apps: Awesome Recipes, Dream Destination, Gefälscht (multi-page). Each targets different real-world patterns.

**Expected results:** Each app surfaces a different mix of violations. Good for regression testing across page types (forms, image galleries, navigation).

---

## W3C Before and After Demonstration (BAD)

**URL**: https://www.w3.org/WAI/demos/bad/  
**Inaccessible version**: https://www.w3.org/WAI/demos/bad/before/home.html  
**Accessible version**: https://www.w3.org/WAI/demos/bad/after/home.html

Official W3C resource showing the same pages in two states: intentionally broken vs. remediated. Covers home, news, tickets, and survey pages.

**Intentional violations include:**
- Missing document language
- No skip navigation
- Missing heading structure
- Form inputs without labels
- Ambiguous link text ("click here", "read more")
- Tables used for layout without proper markup

**Expected results:** "Before" pages should produce substantial violation counts; "after" pages should produce near-zero violations. Useful as a pass/fail baseline to confirm your scanner is detecting and clearing issues correctly.

---

## HTML5 Accessibility

**URL**: https://html5accessibility.com/

Tracks which HTML5 features have accessible browser support. Each feature has its own test page.

**Expected results:** Useful for verifying that ARIA roles, semantic elements (`<nav>`, `<main>`, `<article>`, etc.), and HTML5 input types expose correct accessibility tree information. Not a violation-heavy site — good for testing positive/compliant cases.

---

## Inclusive Components

**URL**: https://inclusive-components.design/

A pattern library of accessible UI components (tabs, toggles, tooltips, cards, data tables) with explanations. Represents best-practice implementations.

**Expected results:** Should produce very few or zero violations — useful as a control/negative test to confirm your scanner doesn't generate false positives against well-authored markup.

---

## WAVE Web Accessibility Evaluation Tool

**URL**: https://wave.webaim.org/

Enter any URL to run an on-demand accessibility scan in the browser. Useful for spot-checking pages outside your normal test suite.

**Expected results:** Interactive — results depend on the URL submitted. Good for manual exploratory testing or validating scanner findings against a second tool.

---

## AccessibilityChecker.org

**URL**: https://www.accessibilitychecker.org/

Free ADA / WCAG checker. Supports WCAG 2.0, 2.1, and 2.2 criteria.

**Expected results:** Provides a structured report by success criterion. Good for cross-referencing your tool's output against an independent scanner.

---

## WebAIM Million Report

**URL**: https://webaim.org/projects/million/

Annual study of the top 1,000,000 home pages. Documents the most common real-world accessibility failures.

**Expected results:** Not a live test page — reference data. Use it to prioritize which violation types to focus on. Top recurring failures: low contrast, missing alt text, missing form labels, empty links, missing document language.

---

## Summary

| Site | Purpose | Violations Present | Good For |
|---|---|---|---|
| Deque MarsCommuter | Realistic app with known issues | Yes (documented) | Primary scanner testing |
| Deque Demo Hub | Multiple app types | Yes | Regression across patterns |
| W3C BAD (before) | Official broken reference | Yes | Pass/fail baseline |
| W3C BAD (after) | Official fixed reference | No | Confirming remediation |
| HTML5 Accessibility | Browser support matrix | Minimal | Positive/semantic testing |
| Inclusive Components | Best-practice patterns | No | False-positive control |
| WAVE | Ad-hoc scanning tool | Depends on URL | Manual cross-check |
| AccessibilityChecker.org | Independent WCAG checker | Depends on URL | Output verification |
| WebAIM Million | Real-world failure data | N/A (reference) | Prioritization guidance |
