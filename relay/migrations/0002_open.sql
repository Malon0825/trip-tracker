-- kept: a reserved place, for pairs made with the private address. Every pair so far was made with it.
ALTER TABLE space ADD COLUMN kept INTEGER NOT NULL DEFAULT 1;
ALTER TABLE space ADD COLUMN bytes INTEGER NOT NULL DEFAULT 0;
ALTER TABLE space ADD COLUMN seen INTEGER NOT NULL DEFAULT 0;
UPDATE space SET seen=made;
-- which sealed photos a pair has here, and how big they are
CREATE TABLE blob(space TEXT NOT NULL, id TEXT NOT NULL, size INTEGER NOT NULL, at INTEGER NOT NULL, PRIMARY KEY(space, id)) WITHOUT ROWID;
