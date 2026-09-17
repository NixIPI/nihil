/* SPDX-License-Identifier: AGPL-3.0-or-later
 * Copyright (C) 2026 Jaxxen
 */

/* Provenance presentation and the mandatory AI notice.
 *
 * Chapters are authored in plain markdown and carry no classes, so everything
 * structural is applied here: provenance blocks are recognised by shape, given
 * their class and their provenance kind, and mirrored into an appendix that the
 * reader can switch to.
 *
 * Inline is the default. Unavoidable provenance is the point of the format —
 * reference mode exists for people who want to read the specification as prose,
 * not to make the quotes easy to skip past permanently. */

(function () {
    "use strict";

    var STORAGE_KEY = "nihil-provenance-mode";
    var CLASSES = ["stated", "selected", "derived"];

    /* A provenance block is a blockquote whose final paragraph is an
     * attribution line: an em dash, the provenance class, and optionally a
     * confidence note. Everything above it is the quote — a Derived requirement
     * has no quote, so the attribution may be the only paragraph. */
    function attributionOf(quote) {
        var paragraphs = quote.querySelectorAll(":scope > p");
        if (paragraphs.length < 1) {
            return null;
        }
        var last = paragraphs[paragraphs.length - 1];
        var text = last.textContent.trim();
        return text.charAt(0) === "—" ? last : null;
    }

    function classOf(attribution) {
        var text = attribution.textContent.toLowerCase();
        for (var i = 0; i < CLASSES.length; i++) {
            if (text.indexOf(CLASSES[i]) !== -1) {
                return CLASSES[i];
            }
        }
        return "derived";
    }

    function markProvenance(content) {
        var appendix = document.createElement("section");
        appendix.id = "provenance-appendix";
        appendix.innerHTML = "<h2>Provenance</h2>";
        var list = document.createElement("ol");
        appendix.appendChild(list);

        var quotes = content.querySelectorAll("blockquote");
        var n = 0;

        quotes.forEach(function (quote) {
            var attribution = attributionOf(quote);
            if (!attribution) {
                return;
            }

            n += 1;
            quote.classList.add("provenance");
            quote.setAttribute("data-class", classOf(attribution));
            quote.id = "provenance-" + n;

            /* Reference marker, shown only in reference mode. It sits where the
             * quote was so the reader can see that something was elided. */
            var ref = document.createElement("sup");
            ref.className = "provenance-ref";
            ref.innerHTML = '<a href="#provenance-item-' + n + '">[' + n + "]</a>";
            quote.parentNode.insertBefore(ref, quote.nextSibling);

            var item = document.createElement("li");
            item.id = "provenance-item-" + n;
            var body = quote.cloneNode(true);
            var bodyAttribution = attributionOf(body);
            if (bodyAttribution) {
                bodyAttribution.remove();
            }
            item.innerHTML =
                body.innerHTML +
                '<span class="provenance-attribution">' +
                attribution.textContent +
                "</span>";
            list.appendChild(item);
        });

        if (n > 0) {
            content.appendChild(appendix);
        }
        return n;
    }

    /* Requirement identifiers are authored as bold `N-<area>-<hex>`. Matching
     * on the whole element avoids touching the same pattern inside code blocks
     * or prose. */
    function markRequirementIds(content) {
        var pattern = /^N-[a-z0-9]+-[0-9a-f]{6}$/;
        content.querySelectorAll("strong").forEach(function (el) {
            if (pattern.test(el.textContent.trim())) {
                el.classList.add("req-id");
            }
        });
    }

    function addFooter(content) {
        if (content.querySelector(".nihil-footer")) {
            return;
        }
        var footer = document.createElement("footer");
        footer.className = "nihil-footer";
        footer.textContent =
            "Documentation assisted by AI—fact-check from the quotes and " +
            "the code. · © Jaxxen & Nihil Contributors · AGPLv3";
        content.appendChild(footer);
    }

    function readMode() {
        try {
            return window.localStorage.getItem(STORAGE_KEY) === "refs"
                ? "refs"
                : "inline";
        } catch (e) {
            return "inline";
        }
    }

    function writeMode(mode) {
        try {
            window.localStorage.setItem(STORAGE_KEY, mode);
        } catch (e) {
            /* Private windows and blocked site data are not errors. */
        }
    }

    var DESCRIPTION = {
        inline: "Quotes are shown beside the requirements they produced. " +
            "Click to collect them into a per-page appendix.",
        refs: "Quotes are collected into a per-page appendix. " +
            "Click to show them inline."
    };

    function applyMode(mode, control) {
        document.documentElement.setAttribute("data-provenance", mode);
        if (!control) {
            return;
        }
        control.querySelectorAll("[data-mode]").forEach(function (segment) {
            segment.classList.toggle(
                "is-active",
                segment.getAttribute("data-mode") === mode
            );
        });
        control.setAttribute("title", DESCRIPTION[mode]);
        control.setAttribute("aria-label", DESCRIPTION[mode]);
    }

    /* One button, not two. Clicking anywhere on the control flips the mode, so
     * there is no step where you have to work out which half to aim at. The
     * segments are labels showing which state is current, not separate targets. */
    function addToggle() {
        var bar = document.querySelector(".right-buttons") ||
            document.querySelector(".menu-bar");
        if (!bar || document.getElementById("provenance-switch")) {
            return null;
        }

        var control = document.createElement("button");
        control.id = "provenance-switch";
        control.type = "button";

        var label = document.createElement("span");
        label.className = "provenance-switch-label";
        label.textContent = "quotes";
        control.appendChild(label);

        var pill = document.createElement("span");
        pill.className = "provenance-switch-pill";
        control.appendChild(pill);

        ["inline", "refs"].forEach(function (mode) {
            var segment = document.createElement("span");
            segment.setAttribute("data-mode", mode);
            segment.textContent = mode;
            pill.appendChild(segment);
        });

        control.addEventListener("click", function () {
            var next =
                document.documentElement.getAttribute("data-provenance") === "refs"
                    ? "inline"
                    : "refs";
            writeMode(next);
            applyMode(next, control);
        });

        bar.appendChild(control);
        balance(control);
        return control;
    }

    /* mdBook centres the title with `flex: 1`, so it sits in whatever space the
     * two button groups leave — widening one side pushes the title off centre.
     * Rather than override mdBook's layout, mirror the control invisibly on the
     * other side so both groups measure the same. It self-corrects when the
     * label hides at narrow widths, because the mirror hides with it. */
    function balance(control) {
        var left = document.querySelector(".left-buttons");
        if (!left || left.querySelector(".provenance-switch-mirror")) {
            return;
        }
        var mirror = control.cloneNode(true);
        mirror.removeAttribute("id");
        mirror.className = "provenance-switch-mirror";
        mirror.setAttribute("aria-hidden", "true");
        mirror.setAttribute("tabindex", "-1");
        left.appendChild(mirror);
    }

    function init() {
        var content = document.querySelector("main") ||
            document.querySelector(".content");
        if (!content) {
            return;
        }
        markProvenance(content);
        markRequirementIds(content);
        addFooter(content);

        /* The switch is a reading preference rather than a per-page control, so
         * it appears everywhere — as mdBook's own theme picker does — and the
         * mode stays consistent while navigating. */
        applyMode(readMode(), addToggle());
    }

    if (document.readyState === "loading") {
        document.addEventListener("DOMContentLoaded", init);
    } else {
        init();
    }
})();
