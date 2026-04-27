"use client";

import { useState } from "react";

export default function Home() {
  const [username, setUsername] = useState("");
  const [email, setEmail] = useState("");
  const [createdUser, setCreatedUser] = useState<null | any>(null);
  
  const [searchId, setSearchId] = useState("");
  const [fetchedUser, setFetchedUser] = useState<null | any>(null);
  const [error, setError] = useState("");
  
  const apiUrl = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000";

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await fetch(`${apiUrl}/api/v1/users`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ username, email }),
      });
      if (!res.ok) throw new Error("Failed to create user");
      const data = await res.json();
      setCreatedUser(data);
      setUsername("");
      setEmail("");
      setError("");
    } catch (err: any) {
      setError(err.message);
    }
  };

  const handleFetch = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await fetch(`${apiUrl}/api/v1/users/${searchId}`);
      if (!res.ok) throw new Error("User not found");
      const data = await res.json();
      setFetchedUser(data);
      setError("");
    } catch (err: any) {
      setFetchedUser(null);
      setError(err.message);
    }
  };

  return (
    <main>
      <h1>Kiwi🥝 Dashboard</h1>
      <p className="subtitle">Rust + Axum + Etcd + Next.js</p>

      {error && (
        <div style={{ color: "#ef4444", marginBottom: "1rem" }}>
          Error: {error}
        </div>
      )}

      <div className="layout-grid">
        <div className="glass-panel">
          <h2>Create User</h2>
          <form onSubmit={handleCreate}>
            <div className="form-group">
              <label>Username</label>
              <input
                type="text"
                className="form-control"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                required
              />
            </div>
            <div className="form-group">
              <label>Email</label>
              <input
                type="email"
                className="form-control"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
              />
            </div>
            <button type="submit" className="btn btn-primary">
              Provision User
            </button>
          </form>

          {createdUser && (
            <div className="result-card">
              <h3>Success</h3>
              <pre>{JSON.stringify(createdUser, null, 2)}</pre>
            </div>
          )}
        </div>

        <div className="glass-panel">
          <h2>Find User</h2>
          <form onSubmit={handleFetch}>
            <div className="form-group">
              <label>User ID (UUID)</label>
              <input
                type="text"
                className="form-control"
                value={searchId}
                onChange={(e) => setSearchId(e.target.value)}
                required
              />
            </div>
            <button type="submit" className="btn btn-primary">
              Fetch Record
            </button>
          </form>

          {fetchedUser && (
            <div className="result-card">
              <h3>User Record</h3>
              <pre>{JSON.stringify(fetchedUser, null, 2)}</pre>
            </div>
          )}
        </div>
      </div>
    </main>
  );
}
