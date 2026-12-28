# The bbxlang language

> If you know BBCode, you already know bbxlang.

bbxlang adds exactly **one new idea** to BBCode: `{{values}}`. Everything else is
tags and attributes, written the way BBCode has always been written.

## 1. BBCode, as you know it

Every classic BBCode tag works and means the same thing:

```bbx
[b]bold[/b] [i]italic[/i] [u]underline[/u] [s]strike[/s]
[url]https://example.com[/url]  [url=https://example.com]a link[/url]
[img]https://example.com/cat.png[/img]
[quote=Ada]Hello![/quote]
[code]fn main() {}[/code]
[color=red]red[/color] [size=5]big[/size] [center]centered[/center]
[spoiler]hidden[/spoiler]
[list]
[*] one
[*] two
[/list]
[list=1]
[*] first
[*] second
[/list]
[hr]
```

- Tag names are case-insensitive: `[B]` is `[b]`.
- Line breaks in text become `<br>`.
- `[[` and `]]` write a literal `[` and `]`.
- `[!-- comments --]` are dropped from the output.
- `[code]`, `[icode]`, `[raw]` and `[noparse]` show their content exactly as written.
- `[*]` and `[hr]` need no closing tag.
- A tag that bbxlang does not know is shown as text, and `bbxlang check` warns about it.

## 2. Attributes

The classic `[tag=value]` still works. Tags can also take named attributes:

```bbx
[url=https://example.com newtab]opens in a new tab[/url]
[alert type=warning title="Heads up"]Careful.[/alert]
[field name=email type=email required]
```

- `name=value` for a single word, `name="with spaces"` for longer text.
- A name alone means `true`: `required`, `newtab`, `striped`.
- Tags that never have content, such as `[field …]` and `[hr]`, need no closing tag. A trailing `/]` is allowed too.

Every tag accepts `id`, `class`, `color` and `bg`.

## 3. Values: `{{…}}`

`{{path}}` inserts data. It works in text and in attributes:

```bbx
Hello {{user.name}}!
You have {{cart.items.length}} items. The first one is {{cart.items.0.title}}.

[card title={{product.name}}]…[/card]
[card title="Welcome, {{user.name}}"]…[/card]
```

- Paths use dots: `a.b.c`. List positions are numbers: `items.0`. `.length` gives the size of a list or text.
- Values are **always escaped**. `{{x}}` can never inject HTML.
- A missing value renders as nothing. `bbxlang check` can warn about it when you pass sample data.
- Lists render as `a, b, c`. Objects and `null` render as nothing.

## 4. Conditions: `[if]`

```bbx
[if {{user.isAdmin}}]
  Admin
[elseif {{user.isMember}}]
  Member
[else]
  Guest
[/if]
```

A condition is "true" the way it is in JavaScript, with one exception: an
empty list is false. So `[if {{items}}]` means "if there are items".

Inside `{{…}}` you can use a small set of operators. That is the whole list:

| Operator | Meaning |
| --- | --- |
| `!a` | not |
| `a && b`, `a \|\| b` | and, or |
| `==` `!=` `<` `<=` `>` `>=` | comparisons |
| `( … )` | grouping |
| `"text"`, `'text'`, `42`, `true`, `false`, `null` | literals |

```bbx
[if {{cart.total >= 50 && !user.banned}}]Free shipping![/if]
Hello {{user.nickname || user.name}}
```

There is no arithmetic, no ternary `?:`, no function calls and no filters.
Do that work in your data before rendering. If you try, bbxlang tells you so.

## 5. Lists: `[each]`

```bbx
[each {{products}} as=p]
  {{index}}. {{p.name}}
[empty]
  Nothing here yet.
[/each]
```

- `as=` names each item. Without it, the item is `{{item}}`.
- `key=` is the field that identifies each item (`key=code`, `key=map.code`), for
  platforms that update the view when the list changes. By default, its `id`.
  It does not change what is shown.
- `{{index}}` is the position, starting at 0.
- `{{first}}` and `{{last}}` are true for the first and the last item
  (`[if {{last}}]…[/if]`). They shadow data roots of the same name inside the
  loop and are not visible inside component bodies.
- `[empty]` is optional and is shown when the list is empty or missing.
- At most 10,000 items are rendered.

## 6. Components

Beyond classic BBCode, bbxlang is a library of official components, so that a page needs none
of its own. They produce semantic, accessible HTML with `bbx-*` classes:

```bbx
[row gap=md align=center]…[/row]   [grid cols=3]…[/grid]   [box pad=md]…[/box]
[card title="Title" image=https://…]Body[/card]
[alert type=success]Saved![/alert]  [badge=info]New[/badge]
[details title="More"]Hidden until opened[/details]
[tabs]
  [tab title="One"]…[/tab]
  [tab title="Two"]…[/tab]
[/tabs]
[table striped][tr][th]Name[/th][/tr][tr][td]Ada[/td][/tr][/table]
[youtube]https://www.youtube.com/watch?v=…[/youtube]
[page-header title=Teams sub="32 teams"][button href=/new icon=plus]New[/button][/page-header]
[stats][stat=Prize value="500 €" icon=trophy][/stats]
[items][item=Ada sub=Referee image=/ada.png href=/u/ada][badge]Staff[/badge][/item][/items]
```

A part whose value is missing is not drawn, and neither is a component that has nothing to
show: `[badge]{{team.seed}}[/badge]` needs no `[if]`. In those that can be empty, such as
`[page-header=Teams]`, the closing tag is only needed when there is content.

The parts of a component can come from `[if]`, `[each]` or a component of yours:
`[tabs][each {{days}} as=day][tab title={{day.name}}]…[/tab][/each][/tabs]`.

See [components.md](components.md) for every tag and attribute. The optional
`@bbxlang/html/bbxlang.css` theme styles them, with CSS variables and dark mode
(see [theme.md](theme.md)).

### Your own components

Define a reusable piece once, with typed props, and use it like any tag. Its
name has a `-`, so it never clashes with an official component:

```bbx
[component name=user-chip]
  [prop name=name required]
  [prop name=tone type=enum values="neutral, success" default=neutral]
  [badge type={{tone}}]{{name}}[/badge] [slot]
[/component]

[user-chip name={{user.name}} tone=success]admin[/user-chip]
```

A component sees only its props; `[slot]` shows the content of a use, with the
data where that content is written. See [user-components.md](user-components.md).

### Styles

`[style]` defines looks with the names and the syntax of CSS, and `style=` uses
them:

```bbx
[style]
notice { padding: md; background: info / 10%; border-radius: md; }
[/style]
[box style=notice]…[/box]
```

See [styles.md](styles.md).

## 7. Actions

Actions connect the page to your code. There is **one attribute**, `action`,
and an optional `value`:

```bbx
[button action=cart.add value={{p.id}}]Add to cart[/button]

[form action=profile.update]
  [field name=email type=email label="Email" required]
  [field name=topics type=select options="News, Releases"]
  [button]Save[/button]
[/form]

[field name=q type=search placeholder="Search…" action=search]
```

| Where | When | Your function receives |
| --- | --- | --- |
| `[button action=…]` | click | its `value` |
| `[form action=…]` | submit | the form data as an object: `{ email, topics }` |
| `[field action=…]` | change | the field's new value |

In a browser it also gets the event, after that. On a server or on another platform there is
none, so what the action needs goes in the `value`: see [What a function gets](platforms.md#what-a-function-gets).

Action names are written as plain text, never as `{{values}}`, so you always
know what a page can call. In the HTML they become `data-bbx-action` and
`data-bbx-value` attributes. The npm runtime wires them for you:

```ts
import { hydrate } from "@bbxlang/html/runtime";

hydrate(element, {
  actions: {
    "cart.add": (id) => cart.add(id),
    "profile.update": async (data) => api.save(data), // the button is aria-busy until it settles
    search: (q) => runSearch(q),
  },
});
```

Not using JavaScript, or using a framework? Read the `data-bbx-*` attributes
yourself. That is the whole contract.

If you give bbxlang the list of actions your app has
(`check(source, { actions: ["cart.add"] })`), an unknown name is an error:
*"unknown action `cart.ad`, did you mean `cart.add`?"*.

## Grammar at a glance

```
document  := (text | value | tag | comment | escape)*
value     := "{{" expr "}}"
tag       := "[" name ("=" default)? attr* "/"? "]" content "[/" name "]"
attr      := name ("=" (word | "quoted text" | value))?
comment   := "[!--" … "--]"
escape    := "[[" | "]]"
if        := "[if" value "]" … ("[elseif" value "]" …)* ("[else]" …)? "[/if]"
each      := "[each" value ("as=" name)? ("key=" path)? "]" … ("[empty]" …)? "[/each]"
component := "[component name=" name-with-dash "]" ("[prop" attr* "]")* … "[/component]"
expr      := or;  or := and ("||" and)*;  and := cmp ("&&" cmp)*
cmp       := unary (("=="|"!="|"<"|"<="|">"|">=") unary)?
unary     := "!" unary | "(" expr ")" | literal | path
path      := name ("." (name | number))*
```
