import { useEffect, useState } from "react";

const TICK_MILLISECONDS = 1_000;
const currentSeconds = () => Math.floor(Date.now() / 1000);

export function useNow(): number {
  const [now, setNow] = useState(currentSeconds);
  useEffect(() => {
    const timer = setInterval(() => setNow(currentSeconds()), TICK_MILLISECONDS);
    return () => clearInterval(timer);
  }, []);
  return now;
}
