import { doc, getDoc, setDoc, updateDoc, serverTimestamp } from "firebase/firestore";
import { db } from "./config";
import { AuthenticatedGoogleUser } from "./auth";

export interface FirestoreUserDocument {
  uid: string;
  email: string;
  displayName: string;
  photoURL: string;
  provider: string;
  createdAt: string;
  lastLoginAt: string;
  isActive: boolean;
}

/**
 * Upsert user document under canonical Firestore path: users/{firebaseUid}
 */
export async function syncUserToFirestore(googleUser: AuthenticatedGoogleUser): Promise<FirestoreUserDocument> {
  const now = new Date().toISOString();

  const syncOperation = async (): Promise<FirestoreUserDocument> => {
    const userRef = doc(db, "users", googleUser.uid);
    const docSnap = await getDoc(userRef);

    if (docSnap.exists()) {
      const existingData = docSnap.data();
      const updatedPayload = {
        displayName: googleUser.displayName || existingData.displayName,
        photoURL: googleUser.photoURL || existingData.photoURL,
        lastLoginAt: now,
        isActive: true,
      };

      await updateDoc(userRef, updatedPayload);

      return {
        uid: googleUser.uid,
        email: googleUser.email,
        displayName: googleUser.displayName || existingData.displayName,
        photoURL: googleUser.photoURL || existingData.photoURL,
        provider: "google",
        createdAt: existingData.createdAt || now,
        lastLoginAt: now,
        isActive: true,
      };
    } else {
      const newDoc: FirestoreUserDocument = {
        uid: googleUser.uid,
        email: googleUser.email,
        displayName: googleUser.displayName,
        photoURL: googleUser.photoURL,
        provider: "google",
        createdAt: now,
        lastLoginAt: now,
        isActive: true,
      };

      await setDoc(userRef, newDoc);
      return newDoc;
    }
  };

  const timeoutFallback = new Promise<FirestoreUserDocument>((resolve) => {
    setTimeout(() => {
      resolve({
        uid: googleUser.uid,
        email: googleUser.email,
        displayName: googleUser.displayName,
        photoURL: googleUser.photoURL,
        provider: "google",
        createdAt: now,
        lastLoginAt: now,
        isActive: true,
      });
    }, 1200);
  });

  try {
    return await Promise.race([syncOperation(), timeoutFallback]);
  } catch (error) {
    console.warn("Firestore sync note (offline or dev rules):", error);
    return {
      uid: googleUser.uid,
      email: googleUser.email,
      displayName: googleUser.displayName,
      photoURL: googleUser.photoURL,
      provider: "google",
      createdAt: now,
      lastLoginAt: now,
      isActive: true,
    };
  }
}
