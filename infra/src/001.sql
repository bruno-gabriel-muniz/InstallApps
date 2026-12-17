CREATE TABLE profiles(id TEXT PRIMARY KEY, name TEXT NOT NULL, normalized TEXT UNIQUE NOT NULL, generation INTEGER NOT NULL, catalog TEXT NOT NULL, context TEXT);
CREATE TABLE versions(profile TEXT REFERENCES profiles(id), script TEXT, id TEXT, revision TEXT NOT NULL, PRIMARY KEY(profile,id));
CREATE INDEX history ON versions(profile,script);
CREATE TABLE runs(profile TEXT REFERENCES profiles(id), id TEXT, data TEXT NOT NULL, active INTEGER NOT NULL, PRIMARY KEY(profile,id));
PRAGMA user_version=1;
