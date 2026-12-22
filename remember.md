Straße mit runden Kurven bauen (Blender 5.3)

Beim Tippen muss die Maus über dem 3D-Fenster sein. S X 2 heißt: nacheinander S, X, 2, dann Enter.

1. Vorbereiten
1. Ctrl+S. Oben links muss Object Mode stehen (sonst Tab).
2. Map und alte Straßen mit dem Auge ausblenden.
3. Shift+C, dann Numpad 7.

2. Teile bauen (jedes mit Shift+A → Mesh → Plane)

┌──────────────┬──────────────────────────────────────────┬─────────────┐
│     Teil     │                  Tippen                  │    Farbe    │
├──────────────┼──────────────────────────────────────────┼─────────────┤
│ Asphalt      │ S X 2, S Y 4                             │ Grau        │
├──────────────┼──────────────────────────────────────────┼─────────────┤
│ Mittelstrich │ S Y 0.1, G Z 0.02                        │ Gelb        │
├──────────────┼──────────────────────────────────────────┼─────────────┤
│ Randlinie    │ S X 2, S Y 0.1, G Y 3.7, G Z 0.02        │ Weiß        │
├──────────────┼──────────────────────────────────────────┼─────────────┤
│ 2. Randlinie │ die Randlinie kopieren: Shift+D, Y, -7.4 │ bleibt Weiß │
└──────────────┴──────────────────────────────────────────┴─────────────┘

3. Zu einem Stück verbinden
1. In der Liste alle Linien mit Ctrl+Klick auswählen, den Asphalt zuletzt. Dann Ctrl+J.
2. Object → Apply → Rotation & Scale.
3. Object → Set Origin → Origin to Geometry.
4. Tab, A, Rechtsklick → Subdivide, unten links Number of Cuts = 4, Tab.

4. Linie zeichnen
1. Map wieder einblenden.
2. Shift+A → Curve → Path, dann Tab.
3. Punkte mit G verschieben, den letzten mit E verlängern. Danach Tab.

5. Stück auf die Linie setzen
1. Die Linie anklicken, Shift+S → Cursor to Selected.
2. Das Straßenstück anklicken, Shift+S → Selection to Cursor.

6. Modifier (Straßenstück anklicken, rechts der Schraubenschlüssel)
1. Generate → Array (Legacy): Fit Type Fit Curve, Curve = deine Linie, Factor X 1, Y 0.
2. Darunter Deform → Curve: Curve Object = deine Linie, Deform Axis X.

7. Anheben: Straßenstück anklicken, G Z 0.05.

8. Exportieren: alte Straßenteile löschen, dann als .glb mit Haken bei Apply Modifiers.

Danach
- Verlauf ändern: nur die Punkte der Linie bearbeiten (Tab, G). Die Straße nie allein zur Seite schieben.
- Weitere Straße: Straße und Linie zusammen auswählen, Shift+D, dann die neue Linie umformen.