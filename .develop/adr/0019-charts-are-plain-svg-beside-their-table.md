---
id: "0019"
title: Charts are plain SVG, beside the table with the same figures
status: accepted — decided by the team under the autonomy grant of 2026-12-27
date: 2026-12-27
author: architect
---

# 0019 Charts are plain SVG, beside the table with the same figures

## Context

SP-012 and SP-013 bring the first charts. They have to answer at a glance, in both themes and at 320 px, be readable without colour, and have the numbers at hand. [[architecture]] §9.1 left chart libraries out, before anybody had drawn one. A new dependency needs the owner.

## Decision

1. **No library.** The product has two forms: bars inside the rows of a table (`CategoryTotals`, in use since SP-004) and columns by month (`MonthColumns`). Both are rectangles on one linear scale, at most 60 months with two marks each. What a library would give, scales of other kinds, animation, zoom, floating boxes, is not asked for.
2. **The table is part of the chart**, not an alternative kept apart. By category, chart and table are one block. By month, the table is right under the drawing. The drawing never holds a value that is not in the table.
3. **Colour comes last.** Marks are told apart by order, by outline against full, or by the side of a line. No pie, and no colour for each category.
4. **Labels are text of the page** where they can be, so that they grow with the letter size and are not made smaller with the drawing.

## Alternatives

- **A chart library** (Recharts, visx, Chart.js). Ready axes and floating boxes. It adds from tens to hundreds of kB and many packages to audit in a program that holds bank data. The default look and the accessibility would be corrected by hand anyway, and one that draws on a canvas cannot be read by a screen reader. To be weighed again if a chart is asked for that is not made of rectangles, or that needs zoom.
- **A line for each of income and spending.** Usual for time. With a month missing or at zero it suggests values between months that do not exist, and two lines that cross are harder to follow than two columns side by side.
- **A line of the difference over the columns.** A third colour on the same marks, and hard to tell from the green in the dark theme for a person with tritanopia. The strip under the columns says the same by its side.

## Consequences

- The scale and the choice of labels are code of ours, small and tested.
- The colours were checked again for these pairs, on the panel of each theme (contrast at least 3:1, difference for colour-blind people): both pass; in the dark theme green and blue, and green and ochre, are close with tritanopia, which is why decision 3 holds.
