import type { Lang } from "../i18n/ui";
import { BASE } from "../site";

/**
 * The single playground example: a small online store page that uses every
 * bbxlang feature (classic BBCode, values, logic, every component, actions,
 * forms, media, comments and escapes). Keep it lint-clean.
 */
const en = `[!-- Welcome to the bbxlang playground! Everything on this page is one template.
     Edit it, switch to the Data tab, or break something and check Problems. --]
[h1]Example Store[/h1]
[p][text muted]Everyday things for your desk, your bag and your home.[/text][/p]

[!-- Values and logic --]
[row gap=sm align=center wrap]
  [text]Hello, [b]{{user.name}}[/b]![/text]
  [if {{user.isAdmin}}]
    [badge type=warning]Admin[/badge]
  [elseif {{user.isMember}}]
    [badge type=info]Member[/badge]
  [else]
    [badge]Guest[/badge]
  [/if]
  [badge type=success]{{cart.count}} in cart[/badge]
[/row]

[if {{cart.total >= 50}}]
  [alert type=success title="Free shipping"]Your cart is over 50 €, shipping is on us.[/alert]
[else]
  [alert]Add a little more to get free shipping over 50 €.[/alert]
[/if]

[h2]Shop[/h2]
[grid cols=3 gap=md]
  [each {{products}} as=p]
    [card title={{p.name}} image={{p.image}} footer="{{p.price}} €"]
      {{p.description}}
      [if {{p.stock == 0}}]
        [badge type=error]Sold out[/badge]
      [elseif {{p.stock < 5}}]
        [badge type=warning]Only {{p.stock}} left[/badge]
      [/if]
      [divider]
      [button action=cart.add value={{p.id}} disabled={{p.stock == 0}}]Add to cart[/button]
    [/card]
  [empty]
    [alert type=warning]No products yet.[/alert]
  [/each]
[/grid]

[h2]Good to know[/h2]
[tabs]
  [tab title="Shipping"]
    [table striped]
      [thead][tr][th]Zone[/th][th align=center]Delivery[/th][th align=right]Cost[/th][/tr][/thead]
      [tbody]
        [each {{shipping}} as=s]
          [tr][td]{{s.zone}}[/td][td align=center]{{s.days}}[/td][td align=right]{{s.cost}} €[/td][/tr]
        [/each]
      [/tbody]
    [/table]
  [/tab]
  [tab title="Reviews"]
    [each {{reviews}} as=r]
      [quote={{r.author}}]{{r.text}}[/quote]
    [/each]
  [/tab]
  [tab title="Video"]
    [youtube title="Product tour"]https://www.youtube.com/watch?v=dQw4w9WgXcQ[/youtube]
  [/tab]
[/tabs]

[h2]Classic BBCode still works[/h2]
[b]Bold[/b], [i]italic[/i], [u]underline[/u], [s]strike[/s] and [mark]highlight[/mark].
H[sub]2[/sub]O at 80 °C, E = mc[sup]2[/sup], press [kbd]Ctrl[/kbd] + [kbd]S[/kbd] to format.
[color=#16a34a]Green[/color], [size=lg]large[/size], [font=serif]serif[/font] and [small]small print[/small].
Write a literal [[b]] with double brackets. [noparse][b]Not bold[/b] {{not a value}}[/noparse]

[quote="Ada Lovelace"]The engine might compose elaborate pieces of music.[/quote]
[list]
[*] Links: [url=https://example.com newtab]example.com[/url] or [email]hello@store.example[/email]
[*] Inline code: [icode]{{user.name}}[/icode]
[*] [spoiler="Secret offer"]Use the code WELCOME10 for 10% off your first order.[/spoiler]
[/list]
[code=bbx][b]Code blocks[/b] are shown exactly as written.[/code]
[hr]

[h2]Layout[/h2]
[grid cols=2 gap=md]
  [column gap=sm]
    [h3]Opening hours[/h3]
    [list=1]
      [each {{hours}} as=h]
        [*] [b]{{h.day}}[/b]: {{h.time}}
      [/each]
    [/list]
  [/column]
  [box pad=md bg=#ecfccb color=#1a2e05]
    [h4]Visit us[/h4]
    [img src=/demo/store.svg alt="The store front" width=120]
    [br]
    [small]12 Example Street, Springfield[/small]
  [/box]
[/grid]
[center][h5]Centered[/h5][/center] [left][h6]Left[/h6][/left] [right][p]Right[/p][/right]

[details title="More media"]
  [video poster=/demo/lamp.svg]https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4[/video]
  [audio]https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3[/audio]
[/details]

[h2]Newsletter[/h2]
[!-- Actions: the playground logs them instead of running them --]
[form action=newsletter.subscribe]
  [grid cols=2 gap=sm]
    [field name=name label="Name" value={{user.name}} required]
    [field name=email type=email label="Email" placeholder="ada@example.com" required]
    [field name=topic type=select label="Interested in" options={{topics}}]
    [field name=frequency type=radio label="How often?" options="Weekly, Monthly"]
    [field name=birthday type=date label="Birthday"]
    [field name=emails type=range label="Emails per month" min=1 max=4 value=2]
  [/grid]
  [field name=notes type=textarea label="Anything else?" rows=2]
  [field name=terms type=checkbox label="I accept the privacy policy" required]
  [row gap=sm]
    [button variant=primary]Subscribe[/button]
    [button action=newsletter.later variant=ghost]Maybe later[/button]
  [/row]
[/form]

[field name=q type=search placeholder="Search the shop…" action=search]
[p align=center][small]Made with [b]bbxlang[/b][/small][/p]
`;


const es = `[!-- ¡Te damos la bienvenida al playground de bbxlang! Toda esta página es una sola plantilla.
     Edítala, cambia a la pestaña Datos, o rompe algo y mira Problemas. --]
[h1]Tienda de ejemplo[/h1]
[p][text muted]Cosas de todos los días para tu escritorio, tu mochila y tu casa.[/text][/p]

[!-- Valores y lógica --]
[row gap=sm align=center wrap]
  [text]Hola, [b]{{user.name}}[/b]![/text]
  [if {{user.isAdmin}}]
    [badge type=warning]Admin[/badge]
  [elseif {{user.isMember}}]
    [badge type=info]Miembro[/badge]
  [else]
    [badge]Invitado[/badge]
  [/if]
  [badge type=success]{{cart.count}} en el carrito[/badge]
[/row]

[if {{cart.total >= 50}}]
  [alert type=success title="Envío gratis"]Tu carrito supera los 50 €, el envío corre por nuestra cuenta.[/alert]
[else]
  [alert]Añade un poco más para tener envío gratis desde 50 €.[/alert]
[/if]

[h2]Tienda[/h2]
[grid cols=3 gap=md]
  [each {{products}} as=p]
    [card title={{p.name}} image={{p.image}} footer="{{p.price}} €"]
      {{p.description}}
      [if {{p.stock == 0}}]
        [badge type=error]Agotado[/badge]
      [elseif {{p.stock < 5}}]
        [badge type=warning]Quedan {{p.stock}}[/badge]
      [/if]
      [divider]
      [button action=cart.add value={{p.id}} disabled={{p.stock == 0}}]Añadir al carrito[/button]
    [/card]
  [empty]
    [alert type=warning]Aún no hay productos.[/alert]
  [/each]
[/grid]

[h2]Información útil[/h2]
[tabs]
  [tab title="Envíos"]
    [table striped]
      [thead][tr][th]Zona[/th][th align=center]Entrega[/th][th align=right]Coste[/th][/tr][/thead]
      [tbody]
        [each {{shipping}} as=s]
          [tr][td]{{s.zone}}[/td][td align=center]{{s.days}}[/td][td align=right]{{s.cost}} €[/td][/tr]
        [/each]
      [/tbody]
    [/table]
  [/tab]
  [tab title="Reseñas"]
    [each {{reviews}} as=r]
      [quote={{r.author}}]{{r.text}}[/quote]
    [/each]
  [/tab]
  [tab title="Video"]
    [youtube title="Recorrido por la tienda"]https://www.youtube.com/watch?v=dQw4w9WgXcQ[/youtube]
  [/tab]
[/tabs]

[h2]El BBCode clásico sigue funcionando[/h2]
[b]Negrita[/b], [i]cursiva[/i], [u]subrayado[/u], [s]tachado[/s] y [mark]resaltado[/mark].
H[sub]2[/sub]O a 80 °C, E = mc[sup]2[/sup], pulsa [kbd]Ctrl[/kbd] + [kbd]S[/kbd] para formatear.
[color=#16a34a]Verde[/color], [size=lg]grande[/size], [font=serif]serif[/font] y [small]letra pequeña[/small].
Escribe un [[b]] literal con corchetes dobles. [noparse][b]Sin negrita[/b] {{no es un valor}}[/noparse]

[quote="Ada Lovelace"]La máquina podría componer piezas musicales elaboradas.[/quote]
[list]
[*] Enlaces: [url=https://example.com newtab]example.com[/url] o [email]hello@store.example[/email]
[*] Código en línea: [icode]{{user.name}}[/icode]
[*] [spoiler="Oferta secreta"]Usa el código WELCOME10 para un 10 % de descuento en tu primer pedido.[/spoiler]
[/list]
[code=bbx][b]Los bloques de código[/b] se muestran tal cual.[/code]
[hr]

[h2]Maquetación[/h2]
[grid cols=2 gap=md]
  [column gap=sm]
    [h3]Horario[/h3]
    [list=1]
      [each {{hours}} as=h]
        [*] [b]{{h.day}}[/b]: {{h.time}}
      [/each]
    [/list]
  [/column]
  [box pad=md bg=#ecfccb color=#1a2e05]
    [h4]Visítanos[/h4]
    [img src=/demo/store.svg alt="La fachada de la tienda" width=120]
    [br]
    [small]Calle Ejemplo 12, Springfield[/small]
  [/box]
[/grid]
[center][h5]Centrado[/h5][/center] [left][h6]Izquierda[/h6][/left] [right][p]Derecha[/p][/right]

[details title="Más multimedia"]
  [video poster=/demo/lamp.svg]https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4[/video]
  [audio]https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3[/audio]
[/details]

[h2]Newsletter[/h2]
[!-- Acciones: el playground las registra en lugar de ejecutarlas --]
[form action=newsletter.subscribe]
  [grid cols=2 gap=sm]
    [field name=name label="Nombre" value={{user.name}} required]
    [field name=email type=email label="Correo" placeholder="ada@example.com" required]
    [field name=topic type=select label="Me interesa" options={{topics}}]
    [field name=frequency type=radio label="¿Cada cuánto?" options="Semanal, Mensual"]
    [field name=birthday type=date label="Cumpleaños"]
    [field name=emails type=range label="Correos al mes" min=1 max=4 value=2]
  [/grid]
  [field name=notes type=textarea label="¿Algo más?" rows=2]
  [field name=terms type=checkbox label="Acepto la política de privacidad" required]
  [row gap=sm]
    [button variant=primary]Suscribirme[/button]
    [button action=newsletter.later variant=ghost]Quizá luego[/button]
  [/row]
[/form]

[field name=q type=search placeholder="Buscar en la tienda…" action=search]
[p align=center][small]Hecho con [b]bbxlang[/b][/small][/p]
`;

const enData = `{
  "user": {
    "name": "Ada",
    "isAdmin": false,
    "isMember": true
  },
  "cart": {
    "count": 3,
    "total": 54
  },
  "products": [
    {
      "id": 1,
      "name": "Notebook",
      "price": 12,
      "stock": 8,
      "image": "/demo/notebook.svg",
      "description": "A5, dotted pages, lies flat when open."
    },
    {
      "id": 2,
      "name": "Desk lamp",
      "price": 39,
      "stock": 0,
      "image": "/demo/lamp.svg",
      "description": "Warm light, adjustable arm."
    },
    {
      "id": 3,
      "name": "Headphones",
      "price": 59,
      "stock": 3,
      "image": "/demo/headphones.svg",
      "description": "Wireless, 30 hours of battery."
    }
  ],
  "shipping": [
    {
      "zone": "Local",
      "days": "1–2 days",
      "cost": 3
    },
    {
      "zone": "National",
      "days": "2–4 days",
      "cost": 5
    },
    {
      "zone": "International",
      "days": "5–10 days",
      "cost": 15
    }
  ],
  "reviews": [
    {
      "author": "Grace",
      "text": "Great quality, and it arrived a day early."
    },
    {
      "author": "Linus",
      "text": "Easy to order, easy to return. Will buy again."
    }
  ],
  "hours": [
    {
      "day": "Monday to Friday",
      "time": "9:00 – 19:00"
    },
    {
      "day": "Saturday",
      "time": "10:00 – 15:00"
    },
    {
      "day": "Sunday",
      "time": "Closed"
    }
  ],
  "topics": [
    "New arrivals",
    "Offers",
    "Guides",
    "Events"
  ]
}
`;

const esData = `{
  "user": {
    "name": "Ada",
    "isAdmin": false,
    "isMember": true
  },
  "cart": {
    "count": 3,
    "total": 54
  },
  "products": [
    {
      "id": 1,
      "name": "Cuaderno",
      "price": 12,
      "stock": 8,
      "image": "/demo/notebook.svg",
      "description": "A5, hojas punteadas, se abre en plano."
    },
    {
      "id": 2,
      "name": "Lámpara de escritorio",
      "price": 39,
      "stock": 0,
      "image": "/demo/lamp.svg",
      "description": "Luz cálida, brazo ajustable."
    },
    {
      "id": 3,
      "name": "Auriculares",
      "price": 59,
      "stock": 3,
      "image": "/demo/headphones.svg",
      "description": "Inalámbricos, 30 horas de batería."
    }
  ],
  "shipping": [
    {
      "zone": "Local",
      "days": "1–2 días",
      "cost": 3
    },
    {
      "zone": "Nacional",
      "days": "2–4 días",
      "cost": 5
    },
    {
      "zone": "Internacional",
      "days": "5–10 días",
      "cost": 15
    }
  ],
  "reviews": [
    {
      "author": "Grace",
      "text": "Muy buena calidad, y llegó un día antes."
    },
    {
      "author": "Linus",
      "text": "Fácil de pedir y de devolver. Volveré a comprar."
    }
  ],
  "hours": [
    {
      "day": "Lunes a viernes",
      "time": "9:00 – 19:00"
    },
    {
      "day": "Sábado",
      "time": "10:00 – 15:00"
    },
    {
      "day": "Domingo",
      "time": "Cerrado"
    }
  ],
  "topics": [
    "Novedades",
    "Ofertas",
    "Guías",
    "Eventos"
  ]
}
`;

// Demo images live in public/demo, under the site base (/bbxlang on GitHub Pages).
const local = (s: string) => s.replaceAll("/demo/", `${BASE}/demo/`);

export const example: Record<Lang, { source: string; data: string }> = {
  en: { source: local(en), data: local(enData) },
  es: { source: local(es), data: local(esData) },
};
