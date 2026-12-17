/** One line of the Protokoll (game::audit::Line). */
export interface LogLine {
    key: string;
    when: string;
    role: string;
    actor: string;
    action: string;
    subject: string;
    detail: string;
}

/** The German name of a role in the Protokoll. */
export const ROLE_NAMES: Record<string, string> = {
    admin: 'Admin',
    gm: 'Spielleitung',
    spieler: 'Spieler',
    system: 'System',
};

const HEADS = ['Zeit', 'Rolle', 'Wer', 'Aktion', 'Betreff', 'Einzelheiten'];

/** A table of log lines (design system: data table, okf/design/components/data-table.md). */
export default function LogTable({ caption, lines }: { caption: string; lines: LogLine[] }) {
    return (
        <table className="w-full text-left text-sm tabular-nums">
            <caption className="sr-only">{caption}</caption>
            <thead className="text-xs text-[#e8e4d8]/60">
                <tr>
                    <th scope="col" className="py-1 pr-4">
                        Zeit
                    </th>
                    <th scope="col" className="pr-4">
                        Rolle
                    </th>
                    <th scope="col" className="pr-4">
                        Wer
                    </th>
                    <th scope="col" className="pr-4">
                        Aktion
                    </th>
                    <th scope="col" className="pr-4">
                        Betreff
                    </th>
                    <th scope="col">Einzelheiten</th>
                </tr>
            </thead>
            <tbody>
                {lines.length === 0 && (
                    <tr>
                        <td colSpan={HEADS.length} className="py-2 text-[#e8e4d8]/60">
                            Keine Zeile passt zum Filter.
                        </td>
                    </tr>
                )}
                {lines.map((line) => (
                    <tr key={line.key} className="border-t border-[#c9a227]/20 hover:bg-[#c9a227]/5">
                        <td className="py-1 pr-4 whitespace-nowrap">{line.when}</td>
                        <td className="pr-4" title={line.role}>
                            {ROLE_NAMES[line.role] ?? line.role}
                        </td>
                        <td className="pr-4">{line.actor}</td>
                        <td className="pr-4 font-mono">{line.action}</td>
                        <td className="pr-4">{line.subject}</td>
                        <td>{line.detail}</td>
                    </tr>
                ))}
            </tbody>
        </table>
    );
}
