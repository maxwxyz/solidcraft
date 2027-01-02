# A rib or web ends at a body of another component and does not reach its own

## What happens

A Rib or Web without a depth grows to the next face. That face can be of any body in the design, also of one in another component that the rib is not joined to. The rib then ends there, in the air or inside the other part, and does not reach the floor of its own body. There is no warning.

## Steps

1. Make a component `Board` with a box from (2, 2, 5) mm, 56 × 36 × 3 mm.
2. Make a component `Housing` with a box from (0, 0, 0) mm, 60 × 40 × 20 mm. Shell it to 2 mm with the top face open. The board lies inside it.
3. In `Housing`, draw a line from (30, 1) to (30, 39) mm on a plane at z = 12 mm.
4. Make a Rib of it: thickness 2 mm, direction normal, no depth.

## Expected

The rib joins the housing, so it runs down to the floor of the housing at z = 2 mm: the housing has 12,432 mm³, as it has without the board.

## Actual

The housing has 12,072 mm³. The rib ends at z = 7 mm, inside the board, and hangs between the two walls.

With a depth of 10 mm it reaches the floor, and the housing has 12,432 mm³.

## Where

Release 0.79.0, Linux. The same with a Web. Both measure to every body there is.

## What this affects

Rebuild as Timeline can put the rebuilt part in the same design, where the imported part is in the same place. A rib that runs on to the next face then ends at the imported one.
