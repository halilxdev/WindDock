// A poster in flat inks: simple shapes on a grid, on warm paper.
import { grain, random, type Ctx } from "../paint";

const PAPER = "#ebe5d6";
const INKS = ["#d1402c", "#21409a", "#e7a324", "#181513"];

export function shapes(ctx: Ctx, width: number, height: number) {
  const next = random(29);

  ctx.fillStyle = PAPER;
  ctx.fillRect(0, 0, width, height);

  // Square cells, four across the short side.
  const cell = Math.min(width, height) / 4;
  const columns = Math.ceil(width / cell - 0.01);
  const rows = Math.ceil(height / cell - 0.01);
  const left = (width - columns * cell) / 2;
  const top = (height - rows * cell) / 2;
  let ink = 0;
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const x = left + column * cell;
      const y = top + row * cell;
      // The left side stays almost blank, where desktop icons live.
      const calm = x + cell / 2 < width * 0.36;
      if (next() < (calm ? 0.9 : 0.16)) continue;
      ink = (ink + 1 + Math.floor(next() * (INKS.length - 1))) % INKS.length;
      const turn = Math.floor(next() * 4);
      const motif = Math.floor(next() * 6);

      ctx.save();
      ctx.translate(x + cell / 2, y + cell / 2);
      ctx.rotate((turn * Math.PI) / 2);
      ctx.translate(-cell / 2, -cell / 2);
      ctx.fillStyle = INKS[ink];
      ctx.beginPath();
      if (motif === 0) {
        ctx.moveTo(0, 0);
        ctx.arc(0, 0, cell, 0, Math.PI / 2);
      } else if (motif === 1) {
        ctx.arc(cell / 2, 0, cell / 2, 0, Math.PI);
      } else if (motif === 2) {
        ctx.arc(cell / 2, cell / 2, cell * 0.42, 0, Math.PI * 2);
      } else if (motif === 3) {
        ctx.moveTo(0, 0);
        ctx.lineTo(cell, 0);
        ctx.lineTo(0, cell);
      } else if (motif === 4) {
        for (let bar = 0; bar < 5; bar++) ctx.rect(0, (bar * cell) / 5, cell, cell / 10);
      } else {
        ctx.rect(0, 0, cell, cell / 2);
      }
      ctx.fill();
      if (motif === 2) {
        ctx.fillStyle = PAPER;
        ctx.beginPath();
        ctx.arc(cell / 2, cell / 2, cell * 0.16, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
  }
  grain(ctx, width, height, 0.05);
}
