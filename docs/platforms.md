# What each component does

How the components behave, without HTML: what a [renderer](renderers.md) for any
platform must do so that a document works the same everywhere. How they look is in the
[theme](theme.md), and their props are in [components.md](components.md).

`@bbxlang/html` with its runtime does all of this on the web.

## Actions

A document only names an action. The app has a function for each name, and the renderer
puts them together.

| Who | Calls it | With |
| --- | --- | --- |
| `button` with `action` | When pressed | Its `value`, as it is in the tree; nothing if it has none |
| `form` with `action` | When sent | An object with the value of each field, by `name` |
| `field` with `action` | When its value is changed and confirmed, not on each key | The new value |
| `pagination` with `action` | When a page is chosen | The number of the page |

### What a function gets

An action is `(value, native)`:

- **`value`** is the same on every platform, and it is always JSON: it can be sent to a
  server, saved or written in a log. It has all that the action needs to work.
- **`native`** is optional, and each platform says what it is. An action that needs it works
  only there, so a renderer never puts in it what a document or a form says.

| Where it runs | `native` |
| --- | --- |
| Browser: `hydrate`, `BbxActions` | The event of the DOM |
| Server | Nothing |
| Another renderer | The event of its platform, or nothing. Its guide must say which |

There is no common `context` with the platform, the screen or the user. The app has them
where it writes the function, which is a closure: a router, the vibration of a phone, a
session.

**A function on a server** never gets `native`: an event has a view and methods such as
`preventDefault()`, which do not exist there. A renderer that can tell that a function is of
a server leaves it out. When a server needs something of it, a function of the client takes
only that part, as JSON:

```ts
const actions = {
  save: (id, event) => saveOnServer(id, { quick: (event as MouseEvent).shiftKey }),
};
```

A server checks what it gets, also `value`: anyone can call it with anything.

### Which function is called

- Each page or screen gives its functions to the document that it shows, and the app can
  have some for all of them. The **closest** one with that name is called, and only that one:
  two screens can have a different `save`, also with the same document.
- It is the function that the app gave last, not the one of when the document was drawn.
- When a screen goes away, so do its functions.
- Only a name that the app gave is an action. In JavaScript, `toString` is not one.

### While it works, and when it fails

- What called it is **busy** until it ends: it says so to assistive technology. A `button`
  or a `form` does not call it again. A `field` does, with each new value.
- An action that does not exist, or fails, goes to an error handler of the app, once. It
  never breaks the document.
- What it returns is for the app: the document does not read it. To show something new, the
  app evaluates the document again with other data.
- A `button` with `disabled` does nothing.
- A `button` with `href` is a link: it opens that page, and has no `type`.

## Links

`url`, and the `href` of every component that has one, such as `button`, `item`, `menu-item`,
`matchup` (also `a-href` and `b-href`), `pagination` and the rows of `standings`; and `back` of
`page-header`.

- A relative link (`/shop`, `?page=2`) goes to another screen of the app: give it to
  its router. `#rules` moves to the element with that `id`.
- The rest open outside: `https:`, `mailto:`, `tel:`. `email` opens a new message to
  `address`.
- A `url` without `href` had an unsafe one: show its content, without a link.
- `newtab` is a hint: ignore it where there are no tabs.

## Forms

`button` has `type`: `submit` sends the form that contains it, `reset` gives the
fields their first value again, and `button` does neither. The tree always has it: when
the author does not write it, it is `button` with `action` or `opens`, else `submit`.
Only one with `href` has none.

Before it calls the action, a form checks `required`, `min`, `max`, `step` and the
format of `email` and `url`. If something is wrong, it says where and does not call it.

| `type` of `field` | Control | Its value in the form |
| --- | --- | --- |
| `text`, `email`, `password`, `url`, `tel`, `search`, `textarea` | Text, with the right keyboard; `textarea` has several lines (`rows`) | Text |
| `number`, `range` | A number, a slider | Number; `null` if it is empty |
| `checkbox` | A box, with `label` next to it | `true` or `false` |
| `radio` | All the `options`, one can be chosen | The `value` of the chosen one, or `null` |
| `select` | A list with the `options`; `placeholder` is a first one with the value `""` | The `value` of the chosen one |
| `switch` | The same as `checkbox`, as a switch | `true` or `false` |
| `checkboxes` | All the `options`, any number of them | A list with the `value` of those chosen |
| `file` | The picker of the system; `accept` says which, `multiple` more than one | The file, or `null`; a list with `multiple`. It is not JSON: only for functions of the app |
| `date`, `time` | The picker of the system | Text: `2026-12-24`, `18:30` |
| `color` | The picker of the system | Text: `#rrggbb` |
| `hidden` | None | Text |

- `value` is the first value. After that, what the reader writes wins, also when the
  data changes.
- For `radio` and `select`, `value` chooses an option if it is the same text. For
  `checkbox`, any value that `[if]` takes as true checks it.
- For `checkboxes`, and `select` with `multiple`, `value` is a list, or the values separated by
  commas.
- `help` is under the control, and `error` in its place when there is one: assistive
  technology must know that the field is wrong.
- A `disabled` field is not in the values.
- `label` is the accessible name; without it, `placeholder`.

`filters` is a form whose fields go to a page: when sent, it opens `href`, or the same screen,
with the value of each field in the query. An app can apply them on each change. `submit` is
the text of its button, and `clear`, if given, that of a link without the fields.

## What has state

The renderer keeps it. The document does not know it, and it stays when the data
changes.

| Component | State | Behavior |
| --- | --- | --- |
| `tabs` | Which `tab` is open: the first one at the start | One title for each `tab`; only the open one shows its content. |
| `details` | Open or closed: `open` at the start | Pressing `title` changes it. |
| `spoiler` | Open or closed: closed at the start | The same. Without `title`, its label is “Spoiler”. |
| `modal` | Open or closed: `open` at the start | `[button opens=id]` opens it over the rest. It closes with its button (named `close`), Escape or the back gesture. |
| `copy` | Just copied, for a moment | A button with its content, which copies `value`. Its accessible name says `label`, and `done` for about 1.5 seconds after copying. |
| `video`, `audio`, `youtube` | Position | With the controls of the system. Nothing plays or downloads the whole file on its own. |

- An open `modal` has the focus, and what is behind cannot be used. When it closes, the
  focus goes back to the button. One that starts open is part of the page: it does not
  block the rest.
- Of the `details` with the same `group`, only one is open at a time.
- A `tab` out of `tabs` is a plain block.

## Dates

`time` shows its content, or `at` if it has none. With `format`, it shows `at` in the
language and the time zone of the reader instead: `date` and `datetime` with the month in
words, `time` without seconds, `relative` as “in 3 days”. The full date must be
available, for example as a tooltip.

An `at` that is not a date is missing: the content stays.

The `time` of `event`, `message` and `matchup` is a text. If it is a date with its hour
(`2026-12-21T18:00:00Z`), it is shown as `datetime`.

`countdown` shows how much is left until `to`, and changes each second; then `done`, or 0.

## Pictures

- `alt` is the accessible text of `img`. Without it, the picture is decoration.
- `avatar` shows `src`; without it, the initials of the first two words of `name`, in
  capitals. `name` is its accessible text.
- In `user`, `media-card`, `matchup` and `standings`, the name is next to the picture:
  assistive technology must not say it twice.
- `flag` shows `src`, or the flag of the country in `code` (on most systems, an
  emoji). Its accessible text is `title`, or `code`.
- `avatar-group` puts its avatars one over another, and `more` as `+3` at the end.

## Icons

`icon`, and the `icon` of other components, is a name. The built-in ones are in
`bbxlang::icons`: `icons::path(name)` is the drawing, a path of 24×24 with a stroke of 2 and
round ends, in the color and the size of the text. An unknown name shows nothing, unless the
app has it. It is decoration, except with `label`, its accessible text.

## What is not there

The tree does not have an element whose optional values are missing: a `stat` without `value`, an
`item` without a title, an image or content. An element whose content is only known when it is
drawn has `needs_content()` in Rust: if what is in it shows nothing, it shows nothing.
In the ones that are there, a text that is missing or `""` has no place of its own.

## Components made of data

**`pagination`**. `page` is kept between 1 and `pages`. It shows the first page, the
last one, the current one and `around` on each side. Between them, `…`; if only one page
is missing, that page. There is a previous and a next one, disabled at the ends. Each
goes to:

1. `prev` or `next`, for the previous and the next one, if given;
2. `href`, with the number in place of `{page}`;
3. `action`, if there is no link.

**`standings`**. The columns are the rank, the name and those of `columns`.

- The rank is the `rank` of the row, or its position. The name is `name`, with `image`
  and `href`.
- `a.b` in a column reads `b` inside of `a`. What is not there is empty.
- The first `top` rows are marked, and so is the one whose `id` is `highlight`: that is
  the reader's, and assistive technology must know it.
- `sub`, `flag` and `badge` (with `badge-type`) of a row go beside its name.
- `zones` marks rows by their position, from 1; the label of a zone goes in its first row.
- Without rows, `empty`.

**`datagrid`**. The same columns, without rank or name. Without `columns`, the keys of the
first row. Numbers are aligned to the end.

**`chart`**. `data` is always a list of `{ label, value }`, with 1,000 points at most.

- `bar`, `line` and `area` go from 0 to `max`, or to the largest value. Negative values
  count as 0, and those over `max` stay at the top.
- `pie` gives each value its part of the total, from the top and clockwise, with the
  six `chart` colors of the theme, in order.
- Each point says its label and its value: under the chart, and to assistive technology.
- `donut` is a `pie` with a hole. `ranking` is a bar for each point, with its label and its value.
- `title` is its accessible name.

**`matchup`, `scoreboard` and `score`**. Side `a` and then side `b`. `winner` marks one, and
in `matchup` the other as the loser; without it, none. A side without a name is not known yet: it
shows `a-from` or `b-from`, or a dash, muted. The children of `scoreboard` are its
`score` rows, with their content between the two results.

**`bracket`**. `matches` is already in the tree as its `round`s, and each `matchup` has its
`number` and where its sides come from. `bbxlang::tree::bracket::layout(&element)` says the place of
each match, in columns and rows, and which ones a line joins: a renderer only gives a size to
both.

**`rating`**. `value` of `max` stars, also with decimals. **`progress`**. `value` of `max`, with
`label`, and `text` or the percentage.

**`steps`**. In order. The `status` must reach assistive technology, not only the color.

## Text

- `code` keeps every space and newline, and so may `icode`. `raw` and `noparse` are
  plain text. `code` may be highlighted by `lang`; an
  unknown `lang` is plain text. `[code=bbx]` can use `bbxlang::tokens`.
- `h1`–`h6` are headings for assistive technology, with their level.
- `mark`, `kbd`, `sub` and `sup` can be plain text where there is no such look.
- In a `row`, `column` or `grid`, spaces and newlines between the children are not
  content.
