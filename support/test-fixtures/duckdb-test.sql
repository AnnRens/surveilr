CREATE SEQUENCE seq;
CREATE TABLE person (
        id              INTEGER PRIMARY KEY DEFAULT NEXTVAL('seq'),
        name            TEXT NOT NULL,
        data            BLOB
);