# Browser support

Generated from `loco_ui::spec::SPECS` by `cargo run -p demo -- spec write`; a test fails when
this file and the spec disagree. The README matrix has the same data feature by feature.

## What is promised

Every page works in any browser that renders HTML and submits forms: with script off, and in
a browser that has none of the features below. What a newer browser adds is behaviour on top
(a popover instead of a disclosure, an update in place instead of a reload), never the only
way to do something.

The server picks one variant per request from what the browser reported
([capabilities](caps.md)). The first view of a new visitor, and any browser that reports
nothing, gets the fallback.

## What is tested

- Firefox and Chrome, current stable, on every push: the enhancement script's behaviour,
  then axe-core on every route in light and dark, with and without the reported features.
- Both again each week on whatever version the CI image then has.
- Blitz, which has no script engine: every route renders and its layout assertions hold.
- WebKitGTK runs the same check and reports; it does not yet hold a release back, and
  Safari itself is not run. Treat the Safari column as read from the compatibility data,
  not measured.

## Per component

The version in each column is the first with every platform feature the component uses, so
from there it behaves as its demo page shows. "not yet" means the engine lacks one of them
and always gets the fallback in the last column.

| Component | Chrome | Firefox | Safari | A browser without them gets |
|---|---|---|---|---|
| Enhancement script | 111 | 144 | 18 | none needed: without the script every form and link is a normal navigation and every data-lui-* attribute is inert |
| Layout | 126 | not yet | 18.2 | plain navigations (root never cross-fades); without light-dark() the page is unthemed black on white |
| Capability beacons | 83 | 69 | 14.1 | unknown browser gets every fallback; the first view always does |
| Button | 135 | 144 | 26.2 | a popover command becomes popovertarget; other commands need the component's own fallback; a shimmer button is at rest without translate |
| Input, checkbox, switch, radio group | 119 | 127 | 16.5 | none needed: native controls; the switch stays a checkbox without appearance: none; a gradient border is a plain one without in oklch gradients |
| Badge | 104 | 72 | 14.1 | none needed; a shimmer badge is at rest without translate |
| Card | 120 | not yet | 26 | none needed; each showpiece effect is at rest without its feature or under reduced motion |
| Icon | 4 | 3 | 3.2 | none needed |
| Avatar | 77 | 75 | 15.4 | the initials are the fallback |
| Stack | 84 | 63 | 14.1 | none needed |
| Cluster | 84 | 63 | 14.1 | none needed |
| Grid | 79 | 75 | 11.1 | none needed |
| Split | 57 | 41 | 12.1 | none needed |
| Calendar | 105 | 121 | 15.4 | without :has() the picked radio's day is not filled in; it is still checked and posts |
| Date picker | 125 | 147 | 26 | without popover the calendar is laid out in the form; .native() is the browser's own control |
| Dialog | 135 | 144 | 26.2 | link to #id opens it through a :target rule, chosen server-side; the confirm footer is a plain form either way |
| Popover menu | 125 | 147 | 26 | no anchor: UA-centred popover; no popover: &lt;details> dropdown (submenus nested); actions are plain post forms either way |
| Tabs | 111 | 144 | 18 | no view transitions: the chip appears on the new tab; the narrow-screen select has a Go button; without container queries the tabs keep their narrow layout |
| Accordion | 1 | 1 | 1 | none needed: every toggle, expand and collapse is a link |
| Combobox | 118 | 118 | 17 | none needed: chips, results and the create row are links and forms |
| Load-more list | 111 | 144 | 18 | plain navigation to ?page=n#more |
| Table | 118 | 144 | 18 | without container queries the table keeps its narrow form, low-priority columns listed under the first cell; otherwise none needed: sorting, filtering, column choice and the bulk form are plain navigations and posts; select-all posts `all=1` with the query instead of ticking boxes |
| Paged table | 10 | 29 | 7 | none needed: every control is a link or a form |
| Wizard | 8 | 16 | 6 | none needed: one form per step, PRG between them |
| Validated form | 123 | not yet | not yet | server re-renders with messages; no early styling; textareas keep their rows; the counter shows the submitted length |
| Error summary | 79 | 110 | 15.4 | where autofocus only works on form controls the summary is still first in the form and read out as an alert |
| Counter | 6 | 29 | 5.1 | none needed |
| Theme toggle | 81 | 96 | 13 | OS preference |
| Flash | 74 | 63 | 10.1 | without CSS animations the message stays |
| UI state | 1 | 1 | 1 | without cookies, state still travels in links on one page |
| Select | 135 | not yet | 27 | plain &lt;select>, chosen server-side |
| Range | 20 | 110 | 12.1 | ticks not drawn |
| Color | 111 | 113 | 16.2 | text field accepting #rrggbb |
| Streaming | 111 | 123 | 16.4 | in-order streaming with in-place splicing |
| Upload | 77 | 75 | 15.4 | none needed: a plain multipart post; the progress bar needs the enhancement script |
| Kanban | 111 | 144 | 18 | without view transitions a moved card is simply in its new column; without container queries the board keeps its narrow, snapping form |
| Sortable list | 120 | 144 | 18 | without view transitions a moved item is simply in its new place |
| Alert | 1 | 1 | 1 | none needed |
| Progress | 84 | 80 | 15.4 | without the pseudo-elements a browser draws its own bar |
| Meter | 6 | 16 | 6 | without the pseudo-elements a browser draws its own meter |
| Tooltip | 60 | 64 | 10.1 | none needed |
| Separator | 1 | 1 | 1 | none needed |
| Toast | 117 | 129 | 17.5 | without CSS animations toasts stay until the next page |
| Breadcrumbs | 12 | 49 | 6 | none needed |
| Skeleton | 74 | 63 | 10.1 | without CSS animations the bars are still |
| Empty state | 1 | 1 | 1 | none needed |
| Stat | 115 | not yet | 26 | none needed; a reveal tile is shown in place without animation-timeline |
| Chart | 49 | 31 | 9.1 | none needed |
| Sidebar | 131 | 143 | 18.4 | the plain column, with no fold button, without ::details-content |
| Navigation menu | 114 | 125 | 17 | a &lt;details> dropdown without popover; a centred panel without anchor positioning |
| Description list | 117 | 110 | 16 | without container queries the terms stay above their details; without subgrid the term column is a fixed 10rem |
| Toggle group | 86 | 85 | 15.4 | none needed |
| Context menu | 114 | 125 | 17 | that of the popover menu: a &lt;details> dropdown |
| One-time code | 84 | not yet | 12.1 | a plain spaced-out field; without autocomplete the code is typed or pasted |
| Drawer | 135 | 144 | 26.2 | link to #id and a :target rule; open from the server |
| Command palette | 118 | 125 | 17 | a &lt;details> disclosure with the same form |
| Marquee | 120 | 112 | 15.5 | at rest: the items wrap and the copy is hidden, without translate or under reduced motion |
| Heading | 133 | not yet | 18.2 | untrimmed line box without text-box; greedy line breaks without balance |
| Text | 1 | 7 | 1.3 | none needed |
| Link | 87 | 70 | 12.1 | none needed |
| Kbd | 10 | 4 | 5.1 | none needed |
| Code | 66 | 91 | 13.1 | select the text: the copy button is hidden until the script shows it |
| Blockquote | 87 | 66 | 14.1 | none needed |
| Prose | 117 | not yet | 26 | greedy line breaks without text-wrap: pretty |
| Container | 79 | 75 | 11.1 | none needed |
| Section | 87 | 66 | 14.1 | none needed |
| Inset | 90 | 81 | 16 | overflow: hidden cuts the same corners |
| Aspect ratio | 88 | 89 | 15 | the box takes its content's height |
| Scroll area | 133 | not yet | not yet | no edge shadows without scroll-state(): the scrollbar alone shows there is more |
| Center | 59 | 45 | 11 | none needed |
| Spacer | 29 | 28 | 9 | an empty block outside a flex container |
| Spinner | 74 | 63 | 10.1 | none needed |
| Indicator | 104 | 72 | 14.1 | none needed |
| Banner | 1 | 1 | 1 | none needed |
| Popover | 128 | 147 | 26 | centred in the viewport without anchor positioning; a &lt;details> disclosure without popover |
| Carousel | 135 | not yet | not yet | fragment links to each slide's id stand in for the scroll buttons and markers |
| Pagination | 105 | 110 | 16 | none needed: every page is a link |
| Steps | 105 | 110 | 16 | none needed: a list of links |
| Timeline | 105 | 121 | 15.4 | none needed |
| Tree | 49 | 49 | 9.1 | none needed: &lt;details> works everywhere |
| Collapsible | 131 | 143 | 18.4 | opens and closes at once without ::details-content |
| Hover card | 142 | not yet | not yet | without interestfor a click opens the card (popovertarget); without popover a &lt;details> |
| Checkbox group | 105 | 121 | 15.4 | none needed: native checkboxes; a ticked card shows no ring without :has() |
| Number | 105 | 121 | 15.4 | none needed: a native number field; a stepper posts the stepped value |
| Search | 118 | 118 | 17 | none needed: an unknown &lt;search> is a block holding the same GET form |
| Rating | 105 | 121 | 15.4 | only the picked star is filled, and hovering fills nothing, without :has() |
| Tag input | 105 | 121 | 15.4 | none needed: Add and remove are page loads that keep the tags in the URL |
| Resizable panes | 105 | 110 | 16 | under 30rem the panes stack and there is no divider |
