export interface Series {
  points: number[];
  color?: string;
}

export interface LineChartProps {
  series: Series[];
  width?: number;
  height?: number;
  pad?: number;
}

export interface BarRowProps {
  label: string;
  pct: number;
  value: React.ReactNode;
}
