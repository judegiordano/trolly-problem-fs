import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export default function App() {
	const [roomId, setRoomId] = useState("");
	const [offerOut, setOfferOut] = useState("");
	const [offerIn, setOfferIn] = useState("");
	const [answerOut, setAnswerOut] = useState("");
	const [answerIn, setAnswerIn] = useState("");
	const [messages, setMessages] = useState<string[]>([]);
	const [msgInput, setMsgInput] = useState("");

	useEffect(() => {
		const unlistenMessage = listen("webrtc-message", (event) => {
			setMessages((m) => [...m, String(event.payload)]);
		});

		const unlistenStatus = listen("webrtc-status", (event) => {
			setMessages((m) => [...m, `[status] ${event.payload}`]);
		});

		return () => {
			unlistenMessage.then((f) => f());
			unlistenStatus.then((f) => f());
		};
	}, []);

	async function createRoom() {
		const id = await invoke<string>("create_room");
		setRoomId(id);
	}

	async function createOffer() {
		const offer = await invoke<string>("create_offer");
		setOfferOut(offer);
	}

	async function acceptOffer() {
		try {
			if (!offerIn.trim()) return;
			console.log({ offerIn });
			const answer = await invoke<string>("accept_offer", { offer_b64: offerIn });
			setAnswerOut(answer);
		} catch (error) {
			console.log({ error });
		}
	}

	async function acceptAnswer() {
		try {
			if (!answerIn.trim()) return;
			await invoke("accept_answer", { answer_b64: answerIn });
		} catch (error) {
			console.log({ error });
		}
	}

	async function sendMessage() {
		if (!msgInput.trim()) return;
		await invoke("send_message", { text: msgInput });
		setMessages((m) => [...m, `[you] ${msgInput}`]);
		setMsgInput("");
	}

	return (
		<div className="p-6 max-w-7xl mx-auto flex flex-col gap-6">

			{/* ---------------- ROOM ---------------- */}
			<div className="card bg-base-200 shadow">
				<div className="card-body gap-4">
					<h2 className="card-title">Room</h2>
					<button className="btn btn-primary w-fit" onClick={createRoom}>
						Create Room
					</button>

					{roomId && (
						<div>
							<div className="font-semibold">Room ID</div>
							<pre className="bg-base-300 p-2 rounded mt-1">{roomId}</pre>
						</div>
					)}
				</div>
			</div>

			{/* ---------------- CREATE OFFER ---------------- */}
			<div className="card bg-base-200 shadow">
				<div className="card-body gap-4">
					<h2 className="card-title">Create Offer (Peer A)</h2>

					<button className="btn btn-secondary w-fit" onClick={createOffer}>
						Create Offer
					</button>

					{offerOut && (
						<div>
							<div className="font-semibold">Offer (share this)</div>
							<textarea
								className="textarea textarea-bordered w-full mt-1"
								rows={6}
								readOnly
								value={offerOut}
							/>
						</div>
					)}
				</div>
			</div>

			{/* ---------------- ACCEPT OFFER -> ANSWER ---------------- */}
			<div className="card bg-base-200 shadow">
				<div className="card-body gap-4">
					<h2 className="card-title">Accept Offer (Peer B → Answer)</h2>

					<textarea
						className="textarea textarea-bordered w-full"
						rows={4}
						placeholder="Paste OFFER here"
						value={offerIn}
						onChange={(e) => setOfferIn(e.target.value)}
					/>

					<button className="btn btn-accent w-fit" onClick={acceptOffer}>
						Generate Answer
					</button>

					{answerOut && (
						<div>
							<div className="font-semibold">Answer (send to Peer A)</div>
							<textarea
								className="textarea textarea-bordered w-full mt-1"
								rows={6}
								readOnly
								value={answerOut}
							/>
						</div>
					)}
				</div>
			</div>

			{/* ---------------- ACCEPT ANSWER (Offer creator) ---------------- */}
			<div className="card bg-base-200 shadow">
				<div className="card-body gap-4">
					<h2 className="card-title">Accept Answer (Peer A)</h2>

					<textarea
						className="textarea textarea-bordered w-full"
						rows={4}
						placeholder="Paste ANSWER here"
						value={answerIn}
						onChange={(e) => setAnswerIn(e.target.value)}
					/>

					<button className="btn btn-primary w-fit" onClick={acceptAnswer}>
						Accept Answer
					</button>
				</div>
			</div>

			{/* ---------------- CHAT ---------------- */}
			<div className="card bg-base-200 shadow">
				<div className="card-body gap-4">
					<h2 className="card-title">Chat</h2>

					<div className="h-56 overflow-y-auto bg-base-300 p-3 rounded">
						{messages.map((m, i) => (
							<div key={i} className="mb-1">
								{m}
							</div>
						))}
					</div>

					<div className="flex gap-2">
						<input
							type="text"
							className="input input-bordered flex-1"
							placeholder="Message..."
							value={msgInput}
							onChange={(e) => setMsgInput(e.target.value)}
						/>
						<button className="btn btn-primary" onClick={sendMessage}>
							Send
						</button>
					</div>
				</div>
			</div>

		</div>
	);
}
