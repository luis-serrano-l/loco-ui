# Screen-reader test script

axe and the keyboard walk in `scripts/browser-check.mjs` check what a program can check: names,
roles, contrast, that Tab reaches every control in the order the page is written in, that focus
can be seen, and that focus goes back to the button after a dialog or menu closes. What a
screen reader says cannot be checked that way. This page is the script for checking it by hand
on the twenty stable builders the README leads with.

Nobody has run it yet. Until the table at the end has a date in it, treat screen-reader
support as untested.

## Setup

Run the demo (`cargo run -p demo`, http://127.0.0.1:3000) and do the whole script twice:

| Pair | Read next | Activate | Headings | Form controls | Landmarks |
|---|---|---|---|---|---|
| NVDA with Firefox (Windows) | Down Arrow | Enter | H | F | D |
| VoiceOver with Safari (macOS) | VO + Right Arrow | VO + Space | VO + Cmd + H | VO + Cmd + J | rotor: VO + U |

VO is Control + Option. In Safari, switch on "Press Tab to highlight each item on a webpage"
(Settings, Advanced), or Tab skips links.

Each step says what to press and what should be said. The exact words differ between the two
readers; what matters is that the name, the role and the state are all said, and nothing more
than once. Write `ok` or what was said instead.

## On every page

| # | Do | Should be said | NVDA | VoiceOver |
|---|---|---|---|---|
| 0.1 | Load `/button`. | The page title, "Button" first. | | |
| 0.2 | Tab once. | "Skip to content", link. | | |
| 0.3 | Press Enter, then read next. | The page's heading, not the sidebar. | | |
| 0.4 | Move by landmark. | Banner, navigation, main, each once. | | |
| 0.5 | Move by heading. | One level 1 heading, then level 2 without a gap. | | |

## The builders

| # | Builder, page | Do | Should be said | NVDA | VoiceOver |
|---|---|---|---|---|---|
| 1.1 | Button, `/button` | Tab to "Save". | "Save", button. | | |
| 1.2 | | Tab to an icon-only button. | Its label ("Delete"), button; the icon is not read. | | |
| 1.3 | Button, `/button?loading=1` | Read the loading button. | Its text, button, unavailable or dimmed, busy. | | |
| 1.4 | | Tab to a button that is a link. | Its text, link. | | |
| 2.1 | Input, `/field` | Tab to the email field. | "Email", edit text, then its hint. | | |
| 2.2 | | Tab to the password field's eye button. | "Show password", toggle button, not pressed. | | |
| 2.3 | | Tab to the switch. | Its label, switch, on or off. | | |
| 2.4 | Input, `/form?errors=1` | Tab to a field with an error. | Label, invalid entry, then the error text. | | |
| 2.5 | Input, `/inputs` | Tab to a radio group. | The group's legend, then the radio, "1 of n". | | |
| 2.6 | | Tab to a range slider. | Label, slider, its value. Look: the thumb has a ring (the keyboard walk cannot see it). | | |
| 3.1 | Select, `/inputs` | Tab to the select, open it with Alt + Down (VO + Space). | Label, combo box or pop-up button, the chosen option; each option as the arrows move. | | |
| 4.1 | Combobox, `/combobox` | Tab to the field, type `r`. | Label, edit text; after typing, the number of matches or the first match, said once. | | |
| 4.2 | | Tab to a match, press Enter. | The match as a button; after Enter the chosen value is said or can be read as a chip with a remove button named for it. | | |
| 5.1 | Form, `/form?errors=1` | Load the page. | The error summary is said without moving: its title, then the list. | | |
| 5.2 | | Activate the first link in the summary. | Focus lands on the field: label, invalid, error. | | |
| 5.3 | Form, `/form` | Move by form control from the top. | Every control has a name; required ones say required. | | |
| 6.1 | Table, `/table` | Move to the table (T in NVDA). | "Files", table, with its row and column counts. | | |
| 6.2 | | Move across a row (Ctrl + Alt + arrows; VO + arrows). | The column header before each cell. | | |
| 6.3 | | Tab to the sorted column's header. | Its name, link or button, sorted descending. | | |
| 6.4 | | Activate another header. | Sorted ascending on the new one; the old one no longer says sorted. Focus is still on a header. | | |
| 6.5 | | Tab to a row's "Row actions". | "Row actions", menu button, collapsed. | | |
| 6.6 | | Tab to the row checkbox. | A name that tells the rows apart, checkbox, not checked. | | |
| 6.7 | | Type in the search field. | The range ("1 to 5 of 12") is said or can be read after the table changes. | | |
| 7.1 | Pagination, `/pagination?page.posts=7` | Move by landmark. | "Pages", navigation. | | |
| 7.2 | | Tab through it. | "Previous", each page number as a link, 7 as the current page. | | |
| 7.3 | Pagination, `/pagination` | Tab to "Previous" on page 1. | "Previous", link, unavailable or dimmed. | | |
| 8.1 | Stat, `/dashboard` | Read the first stat. | Label, value, then the change with its direction in words, not only an arrow. | | |
| 8.2 | | Tab to the stat that is a link. | One link with label and value, not two. | | |
| 9.1 | Badge, `/button` | Read a badge beside a button. | Its text once; a dot or icon in it is not read. | | |
| 10.1 | Empty state, `/dashboard?orders=none` | Read the empty state. | Title as a heading, the text, then its action as a button or link. | | |
| 11.1 | Dialog, `/dialog` | Tab to "Delete account", press Enter. | "Delete account?", dialog; focus is inside it. | | |
| 11.2 | | Read next to the end. | Only the dialog; the page behind is not reachable. | | |
| 11.3 | | Press Escape. | Focus is back on "Delete account", which is said again. | | |
| 11.4 | | Open the drawer ("Filters"). | Its title, dialog; the close button is "Close". | | |
| 12.1 | Menu, `/popover` | Tab to "Account". | "Account", menu button or button with pop-up. | | |
| 12.2 | | Press Enter, then Down Arrow. | The first item, with its position if the reader gives one. | | |
| 12.3 | | Move to "Theme", press Enter. | The submenu's first item is reachable; Escape closes it first. | | |
| 12.4 | | Press Escape. | Focus is back on "Account". | | |
| 13.1 | Tabs, `/tabs` | Tab through the titles. | Each title, link; the open one ("Install") says current. They are links, not ARIA tabs: "tab, 1 of 3" is not expected. | | |
| 13.2 | | Read next from the last title. | The open panel's content follows the titles directly. | | |
| 13.3 | | Activate another title. | The new panel can be read next; the title now says current. | | |
| 14.1 | Flash, `/combobox` | Choose a match (4.2). | The notice the page comes back with is said once, without moving to it. | | |
| 14.2 | Flash, `/app/signin` | Sign in, then sign out. | "Signed out." is said once after the page loads. | | |
| 15.1 | Toast, `/toast` | Press "Send invite". | The toast's text is said once; focus stays on the button. | | |
| 15.2 | | Tab to the toast's close button. | "Dismiss" or "Close", button; after it the toast is gone and focus is not lost at the top of the page. | | |
| 16.1 | Card, `/card` | Read a card with a title. | The title as a heading, the text, then its actions in order. | | |
| 16.2 | | Tab to a card that is one link. | One link named by the title. | | |
| 17.1 | Stack, cluster, grid, split, `/layout` | Read the page top to bottom. | Content in the order it is drawn at 1280px; the layouts add no roles and no names. | | |
| 17.2 | | Zoom to 400% and read again. | The same order. | | |

## Without the script

Repeat 6.4, 6.7, 11.1 to 11.3, 13.3 and 15.1 with `?script=off` on the address. Each is a
page load now, so the reader starts from the page title; what should hold is that the state
is right when read (sorted, current, the dialog open with its close link, the toast present).

## What was run

| Date | Reader and browser, versions | Steps that failed | By |
|---|---|---|---|
| | | | |

A failed step goes to [FINDINGS.md](dev/FINDINGS.md) with the step number and what was said.
