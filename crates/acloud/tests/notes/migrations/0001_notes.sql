CREATE TABLE note (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    "owner" text NOT NULL,
    text text NOT NULL
);
