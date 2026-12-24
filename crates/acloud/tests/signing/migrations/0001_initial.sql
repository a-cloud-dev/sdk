CREATE TABLE "project" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id"),
    UNIQUE ("tenant", "name")
);

CREATE TABLE "note" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "title" text NOT NULL,
    "done" boolean NOT NULL,
    "rank" integer,
    "project" bigint,
    "version" bigint NOT NULL DEFAULT 1,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project") REFERENCES "project" ("tenant", "id")
);
