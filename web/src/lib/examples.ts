/** The templates and data the landing renders with the real engine. */
import type { Translate } from "../i18n";

export function landingExamples(t: Translate) {
  const data = {
    user: { name: "Ada", isAdmin: true },
    cart: { count: 3, total: 54 },
    products: [
      { id: 1, name: t("Notebook"), price: 12, image: "/demo/notebook.svg", description: t("A5, dotted pages.") },
      { id: 2, name: t("Headphones"), price: 59, image: "/demo/headphones.svg", description: t("Wireless, 30 hours of battery.") },
    ],
    tasks: [t("Parse"), t("Check"), t("Render")],
  };

  const heroCode = `[h3]${t("Hello")}, {{user.name}}[/h3]
${t("You have [b]{{cart.count}}[/b] items in your cart.")}

[if {{cart.total >= 50}}]
  [alert type=success]${t("Free shipping unlocked!")}[/alert]
[/if]

[grid cols=2 gap=sm]
  [each {{products}} as=p]
    [card title={{p.name}} image={{p.image}}]
      {{p.description}}
      [button action=cart.add value={{p.id}}]${t("Add")} · {{p.price}} €[/button]
    [/card]
  [/each]
[/grid]`;

  const tour = [
    `[!-- ${t("Classic BBCode works as is")} --]
[b]${t("Bold")}[/b], [i]${t("italic")}[/i] ${t("and")} [url=https://example.com]${t("links")}[/url].

[quote=Ada]${t("The engine might compose music.")}[/quote]

[list]
[*] ${t("Nothing to unlearn")}
[*] ${t("Nothing to migrate")}
[/list]`,
    `${t("Hi [b]{{user.name}}[/b], you have {{cart.count}} items.")}

[!-- ${t("Values work in attributes too")} --]
[badge type=info]${t("{{products.length}} on sale")}[/badge]
[badge]${t("First")}: {{products.0.name}}[/badge]`,
    `[if {{user.isAdmin}}]
  [alert type=warning title="${t("Admin mode")}"]${t("You can edit everything.")}[/alert]
[/if]

[list=1]
  [each {{tasks}} as=t]
    [*] {{t}}
  [empty]
    [*] ${t("Nothing to do")}
  [/each]
[/list]`,
    `[tabs]
  [tab title="${t("Product")}"]
    [card title={{products.0.name}}]
      {{products.0.description}}
      [button action=cart.add value=1]${t("Add to cart")}[/button]
    [/card]
  [/tab]
  [tab title="${t("Shipping")}"]${t("Free over 50 €.")}[/tab]
[/tabs]`,
  ];

  return { data, heroCode, tour };
}
