// Morning light behind panes of frosted glass, in the spirit of the dock itself.
import { canvas, glow, grain, unit, type Ctx } from "../paint";

/** A rounded pane (a disc when `radius` is half its sides), in shares of the picture. */
type Pane = { x: number; y: number; width: number; height: number; radius: number };

export function glass(ctx: Ctx, width: number, height: number) {
  const u = unit(width, height);
  const tall = height > width;

  const sky = ctx.createLinearGradient(0, 0, width, height);
  sky.addColorStop(0, "#dde6fb");
  sky.addColorStop(0.52, "#f4e3ef");
  sky.addColorStop(1, "#daf1ec");
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, width, height);
  glow(ctx, width * 0.14, height * 0.86, 760 * u, "255, 168, 122", 0.6);
  glow(ctx, width * 0.74, height * 0.14, 800 * u, "148, 128, 255", 0.58);
  glow(ctx, width * 0.94, height * 0.82, 660 * u, "66, 196, 222", 0.55);
  glow(ctx, width * 0.46, height * 0.44, 540 * u, "255, 116, 178", 0.4);

  // Two solid beads, for the frost to have something to blur.
  const bead = (x: number, y: number, radius: number, from: string, to: string) => {
    const fill = ctx.createLinearGradient(x - radius, y - radius, x + radius, y + radius);
    fill.addColorStop(0, from);
    fill.addColorStop(1, to);
    ctx.fillStyle = fill;
    ctx.beginPath();
    ctx.arc(x, y, radius, 0, Math.PI * 2);
    ctx.fill();
  };
  const [beadX, beadY] = tall ? [width * 0.36, height * 0.44] : [width * 0.54, height * 0.56];
  bead(beadX, beadY, 168 * u, "#ff9a76", "#ff5c9d");
  bead(tall ? width * 0.8 : width * 0.8, tall ? height * 0.24 : height * 0.24, 112 * u, "#6cc7ff", "#7d6bff");

  const side = Math.min(width, height);
  const disc = (x: number, y: number, radius: number): Pane => ({
    x: x - radius,
    y: y - radius,
    width: radius * 2,
    height: radius * 2,
    radius,
  });
  const panes: Pane[] = tall
    ? [
        disc(width * 0.66, height * 0.33, side * 0.3),
        { x: width * 0.1, y: height * 0.47, width: width * 0.68, height: height * 0.2, radius: 64 * u },
        disc(width * 0.72, height * 0.74, side * 0.14),
      ]
    : [
        disc(width * 0.7, height * 0.38, side * 0.29),
        { x: width * 0.38, y: height * 0.5, width: width * 0.3, height: height * 0.34, radius: 64 * u },
        disc(width * 0.84, height * 0.72, side * 0.12),
      ];

  for (const pane of panes) {
    const [under, copy] = canvas(width, height);
    copy.drawImage(ctx.canvas, 0, 0);
    const shape = new Path2D();
    shape.roundRect(pane.x, pane.y, pane.width, pane.height, pane.radius);

    ctx.save();
    ctx.shadowColor = "rgba(72, 52, 120, 0.24)";
    ctx.shadowBlur = 70 * u;
    ctx.shadowOffsetY = 30 * u;
    ctx.fillStyle = "rgba(255, 255, 255, 0.2)";
    ctx.fill(shape);
    ctx.restore();

    ctx.save();
    ctx.clip(shape);
    ctx.filter = `blur(${34 * u}px)`;
    ctx.drawImage(under, 0, 0);
    ctx.filter = "none";
    const sheen = ctx.createLinearGradient(pane.x, pane.y, pane.x + pane.width * 0.6, pane.y + pane.height);
    sheen.addColorStop(0, "rgba(255, 255, 255, 0.46)");
    sheen.addColorStop(1, "rgba(255, 255, 255, 0.1)");
    ctx.fillStyle = sheen;
    ctx.fill(shape);
    ctx.restore();

    const rim = ctx.createLinearGradient(pane.x, pane.y, pane.x + pane.width, pane.y + pane.height);
    rim.addColorStop(0, "rgba(255, 255, 255, 0.98)");
    rim.addColorStop(0.5, "rgba(255, 255, 255, 0.22)");
    rim.addColorStop(1, "rgba(255, 255, 255, 0.7)");
    ctx.strokeStyle = rim;
    ctx.lineWidth = Math.max(1, 2.4 * u);
    ctx.stroke(shape);
  }

  grain(ctx, width, height, 0.022);
}
