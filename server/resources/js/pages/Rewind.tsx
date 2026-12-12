import { Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

type Card =
    | {
          kind: 'round';
          length_label: string;
          joined_label: string;
          participants: number;
      }
    | { kind: 'buildings'; mines: number; ore_spent: number }
    | { kind: 'standing'; ore: number; mines: number };

const mineWord = (count: number) => (count === 1 ? '1 Mine' : `${count} Minen`);

/** The words of a card; the numbers come from the events of the round. */
function CardText({ card, number }: { card: Card; number: number }) {
    switch (card.kind) {
        case 'round':
            return (
                <>
                    <p className="text-4xl">{card.length_label}</p>
                    <p className="mt-2">Runde {number}: so viel Spielzeit bis zum Rundenende.</p>
                    <p>
                        {card.participants === 1
                            ? 'Du warst der einzige Teilnehmer.'
                            : `Du warst einer von ${card.participants} Teilnehmern, dabei ab Spielzeit ${card.joined_label}.`}
                    </p>
                </>
            );
        case 'buildings':
            return (
                <>
                    <p className="text-4xl">{mineWord(card.mines)}</p>
                    <p className="mt-2">gebaut, für {card.ore_spent} Erz.</p>
                </>
            );
        case 'standing':
            return (
                <>
                    <p className="text-4xl">{card.ore} Erz</p>
                    <p className="mt-2">und {mineWord(card.mines)} beim Rundenende.</p>
                </>
            );
    }
}

const TITLES: Record<Card['kind'], string> = {
    round: 'Deine Runde.',
    buildings: 'Du hast gebaut.',
    standing: 'Dein Stand zum Rundenende.',
};

/** The Runden-Rewind: one card at a time, Zurück and Weiter, the arrow keys. */
export default function Rewind({ number, cards }: { number: number; cards: Card[] }) {
    const [index, setIndex] = useState(0);
    const heading = useRef<HTMLHeadingElement>(null);
    const last = cards.length - 1;
    const turn = (to: number) => setIndex(Math.max(0, Math.min(last, to)));
    useEffect(() => {
        heading.current?.focus();
    }, [index]);
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'ArrowRight') setIndex((shown) => Math.min(last, shown + 1));
            if (event.key === 'ArrowLeft') setIndex((shown) => Math.max(0, shown - 1));
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, [last]);
    const card = cards[index];
    return (
        <main className="min-h-screen bg-[#0b0d12] p-8 text-[#e8e4d8]">
            <h1 className="text-3xl">Dein Runden-Rewind</h1>
            <nav className="mt-2" aria-label="Rewind">
                <Link href="/archiv" className="underline">
                    Zurück zum Archiv
                </Link>
            </nav>
            <ol className="mt-4 flex gap-1" aria-hidden="true">
                {cards.map((entry, place) => (
                    <li
                        key={entry.kind}
                        className={`h-1 flex-1 rounded ${place <= index ? 'bg-[#c9a227]' : 'bg-[#c9a227]/20'}`}
                    />
                ))}
            </ol>
            {card && (
                <section className="mt-6 rounded border border-[#c9a227]/40 p-6" aria-label="Karte">
                    <h2 ref={heading} tabIndex={-1} className="text-xl">
                        {TITLES[card.kind]}
                    </h2>
                    <div className="mt-4">
                        <CardText card={card} number={number} />
                    </div>
                </section>
            )}
            <p aria-live="polite" className="mt-4 text-sm">
                Karte {index + 1} von {cards.length}
            </p>
            <div className="mt-2 flex gap-2">
                <button type="button" className="underline" disabled={index === 0} onClick={() => turn(index - 1)}>
                    Zurück
                </button>
                <button
                    type="button"
                    className="rounded bg-[#c9a227] px-3 py-1 text-[#0b0d12]"
                    disabled={index >= last}
                    onClick={() => turn(index + 1)}
                >
                    Weiter
                </button>
            </div>
        </main>
    );
}
