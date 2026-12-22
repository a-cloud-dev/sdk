CREATE TABLE "board" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "project" bigint,
    PRIMARY KEY ("tenant", "id"),
    FOREIGN KEY ("tenant", "project") REFERENCES "board" ("tenant", "id")
        ON DELETE SET NULL ("project")
);
