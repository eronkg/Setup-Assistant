// Ilustração própria e genérica para cada tipo de aparelho.
const HEX = "M0-22 19-11V11L0 22-19 11V-11Z";

export default function DeviceArt({ kind }: { kind: string }) {
  const screen = (x: number, y: number, w: number, h: number) => (
    <>
      <rect x={x} y={y} width={w} height={h} rx="6" fill="url(#scr)" />
      <path d={HEX} transform={`translate(${x + w / 2} ${y + h / 2})`} fill="#D3C8C2" />
    </>
  );
  return (
    <svg className="art" viewBox="0 0 320 180" role="img" aria-label="Ilustração do aparelho">
      <defs><linearGradient id="scr" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stopColor="#5C8BD9" /><stop offset="1" stopColor="#377D8C" /></linearGradient></defs>
      <ellipse cx="160" cy="165" rx="130" ry="8" fill="#000" opacity=".25" />
      {kind === "handheld" ? (
        <>
          <rect x="12" y="34" width="296" height="116" rx="38" fill="#232628" stroke="#8FB3DA" strokeOpacity=".5" strokeWidth="2" />
          {screen(76, 46, 168, 92)}
          <circle cx="44" cy="70" r="14" fill="#8FB3DA" /><circle cx="276" cy="112" r="14" fill="#8FB3DA" />
          <path d="M39 103h10v9h9v10h-9v9H39v-9h-9v-10h9z" fill="#D3C8C2" />
          {[[276, 59], [264, 71], [288, 71], [276, 83]].map(([x, y]) => <circle key={`${x}${y}`} cx={x} cy={y} r="5" fill="#D3C8C2" />)}
        </>
      ) : kind === "laptop" ? (
        <>
          <rect x="60" y="20" width="200" height="126" rx="12" fill="#232628" />
          {screen(70, 30, 180, 106)}
          <path d="M28 146h264l-10 14H38z" fill="#8FB3DA" />
        </>
      ) : (
        <>
          <rect x="24" y="24" width="200" height="120" rx="10" fill="#232628" />
          {screen(34, 34, 180, 100)}
          <path d="M108 144h32l8 18H100z" fill="#8FB3DA" />
          <rect x="240" y="40" width="54" height="122" rx="10" fill="#232628" /><circle cx="267" cy="60" r="7" fill="#8FB3DA" />
        </>
      )}
    </svg>
  );
}
