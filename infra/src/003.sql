CREATE TABLE revision_capabilities(
    profile TEXT NOT NULL,
    revision TEXT NOT NULL,
    data TEXT NOT NULL,
    PRIMARY KEY(profile, revision),
    FOREIGN KEY(profile, revision) REFERENCES versions(profile, id)
);
