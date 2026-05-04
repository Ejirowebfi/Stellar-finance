import Dexie, { type Table } from "dexie";

export interface TxRecord {
  id?: number;
  type: "deposit" | "withdraw";
  amountXlm: string;
  sharesStxlm: string;
  txHash: string;
  timestamp: number;
  walletAddress: string;
}

class StellarYieldDb extends Dexie {
  transactions!: Table<TxRecord>;

  constructor() {
    super("stellar-yield-protocol");
    this.version(1).stores({
      transactions: "++id, type, walletAddress, timestamp",
    });
  }
}

export const db = new StellarYieldDb();

export async function recordTx(tx: Omit<TxRecord, "id">) {
  return db.transactions.add({ ...tx, timestamp: Date.now() });
}

export async function getTxHistory(walletAddress: string): Promise<TxRecord[]> {
  return db.transactions
    .where("walletAddress")
    .equals(walletAddress)
    .reverse()
    .sortBy("timestamp");
}
