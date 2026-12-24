import { useEffect, useRef } from "react";

const PATH_COUNT = 9;
const STEP_PIXELS = 10;
const SPEED_PIXELS_PER_SECOND = 16;
const SHOCK = 0.014;
const REVERSION = 0.012;
const MAX_FRAME_SECONDS = 0.1;
const FALLBACK_COLOR = "#0a6148";

interface PricePath {
  anchor: number;
  points: number[];
  opacity: number;
  lineWidth: number;
}

function gaussian(): number {
  const u = 1 - Math.random();
  const v = Math.random();
  return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v);
}

function nextPoint(path: PricePath): number {
  const last = path.points.at(-1) ?? path.anchor;
  return last + REVERSION * (path.anchor - last) + SHOCK * gaussian();
}

function fitLength(path: PricePath, length: number): void {
  while (path.points.length < length) {
    path.points.push(nextPoint(path));
  }
  if (path.points.length > length) {
    path.points.splice(0, path.points.length - length);
  }
}

function createPaths(length: number): PricePath[] {
  const highlighted = Math.floor(PATH_COUNT / 2);
  return Array.from({ length: PATH_COUNT }, (_, index) => {
    const anchor = 0.18 + (0.64 * index) / (PATH_COUNT - 1);
    const path: PricePath = {
      anchor,
      points: [anchor],
      opacity: index === highlighted ? 0.55 : 0.1 + 0.12 * Math.random(),
      lineWidth: index === highlighted ? 2 : 1.25,
    };
    fitLength(path, length);
    return path;
  });
}

function accentColor(): string {
  const value = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim();
  return value || FALLBACK_COLOR;
}

function drawPaths(
  context: CanvasRenderingContext2D,
  paths: PricePath[],
  width: number,
  height: number,
  offset: number,
  color: string,
): void {
  context.clearRect(0, 0, width, height);
  context.strokeStyle = color;
  context.lineJoin = "round";
  for (const path of paths) {
    context.beginPath();
    path.points.forEach((point, index) => {
      const x = index * STEP_PIXELS - offset;
      const y = point * height;
      if (index === 0) {
        context.moveTo(x, y);
      } else {
        context.lineTo(x, y);
      }
    });
    context.globalAlpha = path.opacity;
    context.lineWidth = path.lineWidth;
    context.stroke();
  }
  context.globalAlpha = 1;
}

export function LiveBackground() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) {
      return;
    }
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const darkScheme = window.matchMedia("(prefers-color-scheme: dark)");
    let width = window.innerWidth;
    let height = window.innerHeight;
    const paths = createPaths(Math.ceil(width / STEP_PIXELS) + 2);
    let color = accentColor();
    let offset = 0;
    let frame = 0;
    let lastTime = 0;

    const draw = () => drawPaths(context, paths, width, height, offset, color);

    const resize = () => {
      const ratio = window.devicePixelRatio || 1;
      width = window.innerWidth;
      height = window.innerHeight;
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      const length = Math.ceil(width / STEP_PIXELS) + 2;
      for (const path of paths) {
        fitLength(path, length);
      }
      draw();
    };

    const tick = (time: number) => {
      const elapsed = lastTime ? Math.min((time - lastTime) / 1000, MAX_FRAME_SECONDS) : 0;
      lastTime = time;
      offset += SPEED_PIXELS_PER_SECOND * elapsed;
      while (offset >= STEP_PIXELS) {
        offset -= STEP_PIXELS;
        for (const path of paths) {
          path.points.shift();
          path.points.push(nextPoint(path));
        }
      }
      draw();
      frame = requestAnimationFrame(tick);
    };

    const start = () => {
      cancelAnimationFrame(frame);
      lastTime = 0;
      draw();
      if (!reducedMotion.matches) {
        frame = requestAnimationFrame(tick);
      }
    };

    const recolor = () => {
      color = accentColor();
      draw();
    };

    resize();
    start();
    window.addEventListener("resize", resize);
    reducedMotion.addEventListener("change", start);
    darkScheme.addEventListener("change", recolor);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", resize);
      reducedMotion.removeEventListener("change", start);
      darkScheme.removeEventListener("change", recolor);
    };
  }, []);

  return <canvas ref={canvasRef} className="live-background" aria-hidden="true" />;
}
