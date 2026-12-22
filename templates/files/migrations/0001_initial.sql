CREATE TABLE "document" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "title" text NOT NULL,
    "file" text NOT NULL,
    "name" text NOT NULL,
    PRIMARY KEY ("tenant", "id")
);
