// Rejected fixture: a raw <table> (the no-raw-controls plugin); use the kit's `Table`.
export function Rows({ rows }: { rows: string[] }) {
  return (
    <table aria-label="Rows">
      <tbody>
        {rows.map((row) => (
          <tr key={row}>
            <td>{row}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
