CREATE TABLE note (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    "person" text NOT NULL,
    "name" text NOT NULL,
    "etag" text NOT NULL,
    text text NOT NULL,
    UNIQUE ("person", "name")
);
