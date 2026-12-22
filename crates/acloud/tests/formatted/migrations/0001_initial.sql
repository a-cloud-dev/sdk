CREATE TABLE "sheet" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "text" jsonb NOT NULL,
    PRIMARY KEY ("tenant", "id")
);
