// The menu of the game: the groups and windows of the study
// (studie-v3, MENU and MGRP after all parts, 2026-12-12). A window that no
// system has registered yet opens honestly as „noch nicht gebaut“.

/** One entry: the window key of the study, its title and what it is for. */
export interface MenuEntry {
    key: string;
    title: string;
    hint: string;
}

/** A column of the menu. */
export interface MenuGroup {
    title: string;
    entries: MenuEntry[];
}

export const MENU: MenuGroup[] = [
    {
        title: 'Spielen',
        entries: [
            { key: 'cmd', title: 'Kommandozentrale', hint: 'Alle Welten, Aufträge und Warnungen auf einen Blick' },
            { key: 'welten', title: 'Weltenliste', hint: 'Deine Welten nach Galaxie und System, zum Andocken' },
            { key: 'lagebild', title: 'Was dich braucht', hint: 'Höchstens sieben Zeilen: was dich heute braucht' },
            { key: 'research', title: 'Forschung', hint: 'Forschungsbaum und Zielforschung' },
            { key: 'missionen', title: 'Missionen', hint: 'Aufträge allein, zu zweit oder als Raid' },
            { key: 'inventar', title: 'Inventar und Ausrüstung', hint: 'Fundstücke, Ausrüstung und Rezepte' },
            { key: 'herold', title: 'Imperialer Herold', hint: 'Nachrichten und Gerüchte der Runde' },
        ],
    },
    {
        title: 'Flotte und Wege',
        entries: [
            { key: 'ziele', title: 'Ziele', hint: 'Bekannte fremde Welten: angreifen, belagern, ausspähen' },
            {
                key: 'aufklaerung',
                title: 'Aufklärung',
                hint: 'Abwehr gegen Späher, Sternkarte, Spähschädel unterwegs und Berichte',
            },
            {
                key: 'flotten',
                title: 'Flotten und Kommandeure',
                hint: 'Haltung, Zielvorrang, Kommandeure und Nachschub',
            },
            { key: 'werft', title: 'Flottenbaukasten', hint: 'Schiffe aus Rumpf und Teilen bauen' },
            { key: 'verband', title: 'Verbandsangriff', hint: 'Gemeinsame Angriffe planen und beitreten' },
            { key: 'mutter', title: 'Mutterschiffe', hint: 'Bewegliche Stützpunkte deiner Flotte' },
            { key: 'tore', title: 'Sprungtore', hint: 'Wie ein Sprung abläuft und wie die Gilde ein Tor baut' },
            {
                key: 'ord',
                title: 'Ordal und Richtquarz',
                hint: 'Die einzige Quelle für Tore zwischen Galaxien: Abbau, Unruhe, Aufstand',
            },
            { key: 'landkrieg', title: 'Bodenkrieg', hint: 'Armeen, Schlachten und der Truppen-Baukasten' },
        ],
    },
    {
        title: 'Reich',
        entries: [
            { key: 'hof', title: 'Hof und Lagen', hint: 'Wer zählt und was sich entwickelt, auf einer Seite' },
            {
                key: 'tabellen',
                title: 'Reichsübersicht',
                hint: 'Tabellen zum Vergleichen: Welten, Rohstoffe, Flotten, Häuser, Forschung',
            },
            { key: 'verwalt', title: 'Reichsverwaltung', hint: 'Was Forschung dir an Handgriffen abnimmt' },
            { key: 'politik', title: 'Hof und Politik', hint: 'Gesetze, Welten, Thronfolge, Haus und Intrigen' },
            { key: 'rat', title: 'Der Rat', hint: 'Berater je Bereich: Rat, Politik oder Hand' },
            { key: 'chronik', title: 'Chronik', hint: 'Wer was wem getan hat, und warum eine Zahl so ist' },
            { key: 'reich', title: 'Das Reich', hint: 'Alle Welten und Lehen im Überblick' },
            { key: 'spuren', title: 'Spurenkarte', hint: 'Hinweise aller Spieler zum Auge' },
            {
                key: 'einfluss',
                title: 'Einfluss und Korridore',
                hint: 'Anteile je System, Schwellen und Vorteile, Korridore',
            },
        ],
    },
    {
        title: 'Handel und Gilde',
        entries: [
            { key: 'handel', title: 'Handel und Routen', hint: 'Routen, Zölle und Handelsposten' },
            { key: 'handelshaus', title: 'Handelshaus', hint: 'Eine von drei Ausrichtungen, lange gesperrt' },
            { key: 'waren', title: 'Waren und Bedarf', hint: 'Einwohner, Stände und was sie brauchen' },
            { key: 'boerse', title: 'Börse', hint: 'Rohstoffe tauschen, Lieferung per Frachter' },
            { key: 'hanse', title: 'Geld der Hanse', hint: 'Akkreditiv und Richtquarz auf Termin' },
            { key: 'gilde', title: 'Gilde', hint: 'Mitglieder, Ränge und Rechte, Chat' },
            { key: 'soziales', title: 'Soziales', hint: 'Freunde, Nachrichten, Blockliste' },
            { key: 'highscore', title: 'Highscore', hint: 'Rangliste nach Punkten' },
            { key: 'erfolge', title: 'Erfolge', hint: 'Erfolge und tägliche Belohnung' },
        ],
    },
    {
        title: 'Wissen',
        entries: [
            { key: 'rundgang', title: 'Rundgang durch eine Runde', hint: 'Zwölf Stadien, zwölf Entscheidungen' },
            { key: 'lex', title: 'Lexikon', hint: 'Alle Begriffe kurz erklärt' },
            { key: 'news', title: 'Neuigkeiten', hint: 'Was sich im Spiel geändert hat' },
        ],
    },
    {
        title: 'Ich',
        entries: [
            { key: 'profil', title: 'Profil und Logo', hint: 'Name, Logo und Erfahrungsstufe' },
            {
                key: 'konto',
                title: 'Einstellungen und Konto',
                hint: 'Ton, Anzeige, Meldungen, Spiel, Anmeldung und Hilfe',
            },
            { key: 'archiv', title: 'Rundenarchiv', hint: 'Frühere Runden vergleichen' },
            { key: 'ticket', title: 'Hilfe und Tickets', hint: 'Der Spielleitung etwas melden, Antworten lesen' },
        ],
    },
];

/** The title of a window key from the menu, or the key itself. */
export function menuTitle(key: string): string {
    for (const group of MENU) {
        const entry = group.entries.find((candidate) => candidate.key === key);
        if (entry) return entry.title;
    }
    return key;
}
