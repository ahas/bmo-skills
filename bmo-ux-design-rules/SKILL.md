---
name: "bmo-ux-design-rules"
bundle: coder
version: "1.38.0"
description: "The design rules for every screen a worker builds, restyles or reviews. Use before the first edit of any screen and when reviewing one."
---

# UI Design Rules

Every rule here binds. A rule that does not fit a screen is reported, never bent.

## Sweeping a screen before the work is closed

- Once a screen's work is done, sweep it by the rules already read; read this skill and its area files again only
  where the session was summarised since. Sweep only the screens this change built or touched,
  against this file's sections and the area files the change reaches, rule by rule on the running screen:
  hover, press, a scrollbar's edge, Back on a drawer, a phone's width.
- Work split into parts is swept once, in its last part, over every screen any part changed, in other
  repositories too; a part that others follow takes no screen look.
- A sweep is a look, done once by hand at a wide width and a phone's width. It leaves no test
  behind, and it is not repeated for every theme, state, colour or surface.
- Close every dialog, sheet and page form the change reached: untouched, or changed and changed back, it
  must not ask; changed, it must ask, and Back on the question keeps it open with the change.
- Fix what the sweep finds in the same pass. Report the sweep under Checked, naming these rules.
  A place left unmet is named, with why; real work left for somebody goes into the report's 미결.
- A fault of a design more than one screen can carry is fixed, in the same job, on every screen carrying the
  pattern — found by searching the code, not only the screen pointed at — and its rule is written into this
  skill. The report lists the screens swept and fixed and the rule added.

## Stack and components

- Nuxt, Nuxt UI and Tailwind CSS. A reference product is followed for behaviour and layout, never its looks.
- Choose a Nuxt UI component (through the Nuxt UI MCP server, else the `bmo-ux-nuxt-ui` skill), else one
  composed of Nuxt UI components, else one from scratch. Never Reka UI where Nuxt UI has one; navigation
  controls are Nuxt UI's.
- Keep a Nuxt UI component's default padding and gap unless a rule here demands otherwise.
- Never rebuild a general component the interface already has — image viewer, table, menu, dialog,
  properties list, progress bar: use it, and extend it where it falls short.

## Type and icons

- Korean and UI text in Apple SD Gothic Neo, self-hosted, Pretendard behind it; only the weights used, with
  tabular figures, preloaded. English machine text in CaskaydiaCove Nerd Font.
- Icons from Material Symbols; file types from the Material Icon Theme. Code in a viewer is highlighted.
- Sizes: caption, metadata, table and secondary text `text-sm`; body `text-base`; subtitle `text-lg`; title
  `text-xl`; section title `text-2xl`; page title `text-3xl`; large page title `text-4xl`. Never `text-xs`.

## Numbers

- Thousands separators always; tabular figures on a number that changes.
- A total split into parts: short labels joined by a middle dot (`R · W · CR · CW`) and a proportional bar.
  Shares of one whole stand as one group of bars on shared columns; a figure with no whole keeps its bar's
  place empty.
- A count badge beside a label is one small pill: caption size, tabular figures, no taller than the label, a
  tint of its colour (accent when it is news, neutral when it only counts), rounded ends, declared once.
- A measured value in its physical unit (GB, W, °C, MHz, RPM, V), one unit and precision per kind; a share
  stands only after a value with a whole (`12.3 / 32.0 GB 38%`) or for a unitless value; an unread figure
  says so.
- A future time as the time remaining ("3시간 남음"). Progress as `n/n n%` with no words, the percentage always
  where the target is fixed; where each finished piece appears as it arrives, a spinning mark alone.

## Colour and contrast

- Muted text still contrasts clearly. A badge's words read at 4.5:1 on every surface and theme: a darker step
  of the same colour where needed, set once for every badge and measured in the browser once, when the shade is chosen.
- Every clickable element differs from its rest colour on hover and on press (a Nuxt UI ghost button
  already does); a library component's own states, such as USwitch's, are left as shipped.
- Waveforms, visualisers and progress fills are solid: the accent for done, one dimmed colour for the rest,
  a hard edge between.
- People told apart by colour take at most eight theme colour tokens at 4.5:1, chosen by the person's lasting
  number, declared once.
- A region with its own background sets its own text colour, and a background fills its region edge to edge
  with the padding inside it.

## Focus

- A ring only for keyboard focus (`:focus-visible`), one shared style declared as tokens: the theme's accent at
  3:1, 2px, a small gap outside the element; inside the edge in a box that clips; around the whole row where
  the pressed control is smaller than the row. A component sets only whether and where it is drawn.
- A field shows focus on its edge in the accent, or a background step up where it has no edge; a bar written
  in steps its background up and takes the accent edge only for keyboard focus.

## Corners

- Only the shared tiers read off the library's radius token: small (chip, badge), medium (button, field), large
  (card, panel, bubble, input box), round (face, dot).
- Inside a rounded box, an element nearer the edge than the radius takes the radius less its inset; a picture
  to the edge is cut by the box. Chips side by side share tier, height and padding.

## Spacing

- 8–16px between containers and their contents, every value a multiple of 4px, one padding per page or modal.
- One gap inside a group, one larger gap between groups; a component default that breaks this is overridden.
  Small elements among larger content sit in a container of their own.
- An element held to the top of a multi-line row's edge is inset from the edge as much as from the top,
  measured on the row's highlight box.
- Everything side by side in a header — title, marks, icons, avatars, badges, buttons — is centred on one
  axis, set once on the row.

## Boxes and what they show

- A box ends where what it shows ends: a line folded, clamped or scrolled out of sight takes no height and
  keeps no room, in the layout and in any measurement taken of it.
- A block inside a box — a quote, a code block, a table, a card, a folding block — takes the box's whole width,
  folded or open, and folding or opening it never changes the box's width.
- Opening a folding block and folding it again returns the box that holds it to its first width and height,
  however often it is repeated, and leaves no empty room below.
- A folding block standing folded to a cut-off part of its contents shows a soft fade at its foot, so
  folded reads apart from open; opened, it has none.
- Room kept for something laid over one corner of a box narrows only what stands beside that thing, never a
  block above it.

## Borders and dividers

- A containing box is one layer deep: groups inside are parted by titles and spacing, repeated press targets
  by one background step with no border.
- A drawing whose cells are its content is lines and fills, never stacked boxes.
- A divider stands only between different groups, never at a box's edge or a region's start or end; it reaches
  its container's border. Neighbouring headers' borders line up, lines meet with no gap, one panel draws a
  shared edge, and a hairline lands on whole pixels, never moved by a transform. Dividers inside a flow of
  content are the content's.

## The rules by area

Read the area files the work reaches before the first edit.

- `layout.md` — page layout and content width, scrolling, tab bars, view switches, toolbars and top bars.
- `controls.md` — forms, buttons and menus, search: where a field's description and error stand, a row of
  several fields, where a submit button stands, asking before changes are thrown away, how wide a dropped
  list is, a select whose list searches.
- `notices.md` — messages, notices, confirmations and always-visible indicators.
- `lists.md` — tables, list items, reordering and choosing, navigators, conversations.
- `floating.md` — modals, drawers, popovers, sheets, tooltips and Back.
- `motion.md` — anything that moves, comes, goes, grows, or changes what a list or a tab shows.
- `loading.md` — skeletons and empty states.

## Interaction and state

- A button that refreshes or switches a state shows a spinner on itself until done; a work-in-progress icon
  spins; an element that already shimmers carries no spinner.
- Status is a compact icon in a list and a chip with text on a detail page.
- A transient element — notice, toast — stands above persistent ones, drawn into the page's body.

## Mobile

- Every screen works at a Galaxy S25 in portrait: toolbars and tab bars in one row's height, the body kept on
  screen; a region that chooses what the body shows, or that is consulted beside it, opens as a bottom drawer
  from one button; only peer views switch by a view switch.
- A long press cancels once the finger slides past the touch distance (about 10px) or the content scrolls;
  once fired, what it opened stays; every long press uses one shared mechanism.
- On a phone Enter inserts a line break and the button sends; an input or a bottom bar stays above the
  virtual keyboard.

## UI wording

- Item descriptions are short; a full sentence ending in `.` is followed by a line break.
- Labels are terse: no particles ('파일 리뷰', not '파일에 리뷰'), nothing the screen already shows, an action
  button names the action alone ('저장'), no over-explaining ('사유 (선택)').
- The common word is written, Sino-Korean or loanword included ('위치', '툴바', '빌트인'), never a purified
  coinage; no English inside Korean text but identifiers, commands, file and product names. Before
  writing Korean text, read the project's wording guide where it has one, and `bmo-ux-wording` where
  your run carries it.
- A running sentence, the words under a field among them, breaks its lines between words, never
  inside a Korean word; a string with no space in it, an address or a path, still breaks inside its
  box rather than run past it. It is set once in the base stylesheet, never per screen.
- No sentence introducing what a screen is; guidance only in an empty or error state, in one line. A screen
  never explains its own internals or fallbacks.
